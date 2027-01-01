//! The map in the bottom right corner, turned like the screen: walking up on
//! the map is walking up in the game.

use std::array;

use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    tasks::{ComputeTaskPool, ParallelSliceMut},
};

use super::{
    BUFF, GOLD, GREEN, INK, RED, TEXT,
    battle::team_color,
    style::{RIM, rim},
    waypoint::Waypoint,
};
use crate::{
    actors::{ActorKind, Position},
    battle::{Battle, Team},
    combat::damage::Dead,
    config::{MAP_SEED, MAP_SIZE, WORLD_SIZE},
    dungeons::{FLOORS, MAP_SIDE, Slot, Storey, Stragglers},
    online::LocalPlayer,
    render::{DrawSet, dungeons::Unseen},
    selection::Tracked,
    social::Companions,
    state::AppState,
    world::{
        city::City,
        grid::{Ground, Map, Prop, Zone, tile_center},
        island::{ISLAND, is_in_the_sky},
        random::{layered_noise, noise},
    },
};

const VIEW: Vec2 = Vec2::new(216.0, 128.0);
/// Footprint used by adjacent windows, including the frame.
pub const WIDTH: f32 = VIEW.x + 2.0 * RIM;
pub const HEIGHT: f32 = VIEW.y + 2.0 * RIM;
/// Pixels of the interface for each pixel of the picture.
const ZOOM: f32 = 2.0;
/// Pixels painted for each one that [`Area`] counts.
const DETAIL: f32 = 2.0;
/// Marks drawn at most, besides the fixed ones.
pub(super) const MARKS: usize = 48;
/// A tower takes the color of its owner: it is smaller than a base, and round,
/// not to look like one more base.
const BASE_SIDE: f32 = 22.0;
const TOWER_SIDE: f32 = 12.0;
const CRAFTER_SIDE: f32 = 9.0;
/// One of the last enemies of a floor.
const LAST_SIDE: f32 = 9.0;

/// Part of the map in one picture: a square, from its first tile.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Area {
    from: Vec2,
    side: f32,
}

const SKY_SIDE: f32 = 96.0;
pub(super) const WORLD: Area = Area {
    from: Vec2::ZERO,
    side: WORLD_SIZE as f32,
};
const SKY: Area = Area {
    from: Vec2::splat(MAP_SIZE as f32 - SKY_SIDE),
    side: SKY_SIDE,
};

impl Default for Area {
    fn default() -> Self {
        WORLD
    }
}

impl Area {
    /// The one of who stands there: the world, the island or a floor of a dungeon.
    pub(super) fn around(at: Vec2) -> Self {
        if is_in_the_sky(at) {
            SKY
        } else {
            Storey::at(at).map_or(WORLD, Self::of)
        }
    }

    fn of(storey: Storey) -> Self {
        Self {
            from: storey.corner().as_vec2(),
            side: MAP_SIDE as f32,
        }
    }

    fn contains(self, ground: Vec2) -> bool {
        let local = ground - self.from;
        local.min_element() >= 0.0 && local.max_element() < self.side
    }

    /// Width of the picture; it is half as tall.
    fn width(self) -> f32 {
        self.side * 2.0
    }

    /// Pixel of a ground position, with the same view as the game.
    fn pixel(self, ground: Vec2) -> Vec2 {
        let local = ground - self.from;
        Vec2::new(local.x - local.y + self.side, (local.x + local.y) / 2.0)
    }

    /// The same as a part of the picture, from zero to one on both axes.
    pub(super) fn part(self, ground: Vec2) -> Vec2 {
        self.pixel(ground) / Vec2::new(self.width(), self.width() / 2.0)
    }

    /// The ground at a part of the picture: the opposite of [`Self::part`].
    pub(super) fn ground_at(self, part: Vec2) -> Vec2 {
        self.ground(part * Vec2::new(self.width(), self.width() / 2.0))
    }

    fn ground(self, pixel: Vec2) -> Vec2 {
        let (across, down) = (pixel.x - self.side, pixel.y * 2.0);
        Vec2::new(down + across, down - across) / 2.0 + self.from
    }
}

/// Shared with the large map.
#[derive(Resource)]
pub(super) struct Pictures {
    world: Handle<Image>,
    sky: Handle<Image>,
    /// In the order of [`Storey::floor`]. The copies of a dungeon are all the
    /// same.
    floors: [Handle<Image>; FLOORS],
}

impl Pictures {
    /// The one of [`Area::around`] the same place.
    pub(super) fn around(&self, at: Vec2) -> &Handle<Image> {
        if is_in_the_sky(at) {
            &self.sky
        } else if let Some(storey) = Storey::at(at) {
            &self.floors[storey.floor()]
        } else {
            &self.world
        }
    }
}

#[derive(Component)]
pub struct Minimap;
#[derive(Component)]
struct Picture;
/// Marks are used in order; those left over are hidden.
#[derive(Component)]
struct Mark(usize);

pub struct MinimapPlugin;

impl Plugin for MinimapPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Playing), spawn)
            .add_systems(
                Update,
                update
                    .after(DrawSet::Place)
                    .run_if(in_state(AppState::Playing)),
            );
    }
}

/// What the picture shows of a tile.
#[derive(Clone, Copy)]
struct Spot {
    tone: Vec3,
    /// People made it: its sides are straight.
    is_built: bool,
}

/// What stands on a tile, seen from above: its colour, and its half width in
/// pixels of the picture.
type Crown = (Vec3, f32);

/// The map as if somebody had painted it: soft borders that wander, patches of
/// light, and a dab of colour for each tree.
fn paint(map: &Map, area: Area) -> Image {
    let side = area.side as i32;
    let corner = area.from.as_ivec2();
    let tiles = || (0..side * side).map(|index| corner + IVec2::new(index % side, index / side));
    let spots: Vec<Option<Spot>> = tiles().map(|at| spot(map, at)).collect();
    let spot_at = |local: IVec2| {
        let is_inside = local.min_element() >= 0 && local.max_element() < side;
        // The corners of the picture are outside: there may be other floors.
        is_inside
            .then(|| spots[(local.y * side + local.x) as usize])
            .flatten()
    };
    let size = (Vec2::new(area.width(), area.width() / 2.0) * DETAIL).as_uvec2();
    let mut colors = vec![Vec4::ZERO; (size.x * size.y) as usize];
    let row = size.x as usize;
    colors.par_chunk_map_mut(ComputeTaskPool::get(), row, |y, line| {
        for (x, color) in line.iter_mut().enumerate() {
            let pixel = (Vec2::new(x as f32, y as f32) + 0.5) / DETAIL;
            let mut local = area.ground(pixel) - area.from;
            if local.min_element() < -1.0 || local.max_element() > area.side + 1.0 {
                continue;
            }
            if spot_at(local.floor().as_ivec2()).is_some_and(|spot| !spot.is_built) {
                let bend = |seed: u64| noise(MAP_SEED ^ seed, local.x / 2.6, local.y / 2.6) - 0.5;
                local += Vec2::new(bend(31), bend(32)) * 2.2;
            }
            // Between the middles of the four nearest tiles.
            let (first, part) = ((local - 0.5).floor(), (local - 0.5).fract_gl());
            let mut sum = Vec4::ZERO;
            for step in [IVec2::ZERO, IVec2::X, IVec2::Y, IVec2::ONE] {
                let weight = Vec2::select(step.cmpeq(IVec2::ONE), part, 1.0 - part);
                if let Some(spot) = spot_at(first.as_ivec2() + step) {
                    sum += spot.tone.extend(1.0) * weight.x * weight.y;
                }
            }
            if sum.w < 0.01 {
                continue;
            }
            let patch = layered_noise(MAP_SEED ^ 33, local.x / 9.0, local.y / 9.0);
            let brush = noise(MAP_SEED ^ 34, local.x * 0.5 + local.y * 1.1, local.y * 0.4);
            let light = 0.8 + 0.28 * patch + 0.14 * brush;
            *color = (sum.truncate() / sum.w * light).extend(sum.w);
        }
    });
    // From the farthest, so that the nearest ones are over the others.
    for at in tiles() {
        if let Some(crown) = crown(map, at) {
            let middle = area.pixel(tile_center(at)) * DETAIL;
            dab(&mut colors, size.as_ivec2(), middle, crown);
        }
    }
    let byte = |part: f32| (part.clamp(0.0, 1.0) * 255.0) as u8;
    let pixels = colors.iter().flat_map(|color| color.to_array().map(byte));
    let mut picture = Image::new(
        Extent3d {
            width: size.x,
            height: size.y,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels.collect(),
        TextureFormat::Rgba8UnormSrgb,
        // Only the copy for the graphics card is kept.
        RenderAssetUsages::RENDER_WORLD,
    );
    picture.sampler = ImageSampler::linear();
    picture
}

/// A round crown with the sun on its left, over its own shadow.
fn dab(colors: &mut [Vec4], size: IVec2, middle: Vec2, (tone, half): Crown) {
    let reach = half.ceil() as i32 + 2;
    let start = middle.floor().as_ivec2();
    for y in -reach..=reach {
        for x in -reach..=reach {
            let at = start + IVec2::new(x, y);
            if at.cmplt(IVec2::ZERO).any() || at.cmpge(size).any() {
                continue;
            }
            let color = &mut colors[(at.y * size.x + at.x) as usize];
            let away = (at.as_vec2() + 0.5 - middle) / half;
            let shadow = (1.6 - (away - Vec2::new(0.45, 0.45)).length() * 1.5).clamp(0.0, 1.0);
            let cover = ((1.0 - away.length()) * half + 0.5).clamp(0.0, 1.0);
            let light = 0.86 - 0.14 * (away.x + away.y);
            let shaded = color.truncate() * (1.0 - 0.3 * shadow);
            *color = shaded.lerp(tone * light, 0.85 * cover).extend(color.w);
        }
    }
}

/// `None` where there is nothing to stand on.
fn spot(map: &Map, at: IVec2) -> Option<Spot> {
    let tile = map.tile(at).filter(|tile| !tile.is_void())?;
    let built = |tone| {
        Some(Spot {
            tone: painted(tone),
            is_built: true,
        })
    };
    if let Some(city) = map.city.filter(|city| city.is_paved(at)) {
        return built(if city.has_palisade(at) {
            [74, 47, 32]
        } else if city.buildings().any(|building| building.covers(at)) {
            [150, 68, 40]
        } else {
            [142, 116, 98]
        });
    }
    if tile.stairs().is_some() {
        return built([192, 170, 138]);
    }
    if tile.is_wall() {
        return built([58, 48, 60]);
    }
    let ground = match (tile.ground(), tile.zone()) {
        (Ground::Path, _) => [188, 134, 78],
        (Ground::Arena, _) => [92, 70, 76],
        (Ground::Sky, _) => [124, 116, 64],
        (_, Zone::Meadow) => [116, 106, 52],
        (_, Zone::Forest) => [84, 76, 42],
        (_, Zone::Rocks) => [98, 80, 88],
        (_, Zone::Ash) => [72, 56, 62],
    };
    // The foot of high ground is dark, and it is lighter the more it rises.
    let is_foot = [IVec2::NEG_X, IVec2::NEG_Y, IVec2::X, IVec2::Y]
        .into_iter()
        .filter_map(|side| map.tile(at + side))
        .any(|next| next.stairs().is_none() && next.height() > tile.height());
    let keep = if is_foot {
        0.45
    } else {
        1.0 + 0.09 * f32::from(tile.height())
    };
    Some(Spot {
        tone: painted(ground) * keep,
        is_built: false,
    })
}

/// The autumn of the trees, and the rocks that stop who walks.
fn crown(map: &Map, at: IVec2) -> Option<Crown> {
    let tile = map.tile(at).filter(|tile| !tile.is_void())?;
    let (tone, half) = match tile.prop()? {
        Prop::Oak => ([150, 50, 36], 3.2),
        Prop::Birch => ([158, 102, 38], 2.8),
        Prop::Pine => ([54, 72, 48], 2.8),
        Prop::DeadTree => ([70, 54, 50], 1.6),
        Prop::Bush => ([122, 54, 36], 1.5),
        Prop::Boulder | Prop::Pillar => ([112, 98, 100], 2.0),
        Prop::Crystal => ([120, 90, 176], 2.0),
        _ => return None,
    };
    Some((painted(tone), half))
}

fn painted(tone: [u8; 3]) -> Vec3 {
    Vec3::from(tone.map(f32::from)) / 255.0
}

fn spawn(
    mut commands: Commands,
    map: Res<Map>,
    pictures: Option<Res<Pictures>>,
    mut images: ResMut<Assets<Image>>,
) {
    // The map never changes: the pictures are made the first time.
    let world = match pictures {
        Some(pictures) => pictures.world.clone(),
        None => {
            let world = images.add(paint(&map, WORLD));
            commands.insert_resource(Pictures {
                world: world.clone(),
                sky: images.add(paint(&map, SKY)),
                floors: array::from_fn(|index| {
                    let mut storeys = Slot::all().flat_map(Slot::storeys);
                    let storey = storeys.find(|storey| storey.floor() == index);
                    let area = storey.map_or(SKY, Area::of);
                    images.add(paint(&map, area))
                }),
            });
            world
        }
    };
    commands
        .spawn((
            Minimap,
            Node {
                position_type: PositionType::Absolute,
                right: px(14),
                bottom: px(16),
                width: px(WIDTH),
                height: px(HEIGHT),
                padding: px(RIM).all(),
                border_radius: BorderRadius::all(px(20)),
                ..default()
            },
            BackgroundColor(INK),
            // A window dragged here must stay above, or nobody could take it.
            GlobalZIndex(-1),
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|outer| {
            outer
                .spawn((
                    Node {
                        width: px(VIEW.x),
                        height: px(VIEW.y),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|frame| {
                    frame.spawn((
                        Picture,
                        Node {
                            position_type: PositionType::Absolute,
                            ..default()
                        },
                        ImageNode {
                            image: world,
                            image_mode: NodeImageMode::Stretch,
                            ..default()
                        },
                        Pickable::IGNORE,
                    ));
                    for index in 0..MARKS {
                        frame.spawn((Mark(index), blank_mark()));
                    }
                });
            outer.spawn(rim(0.0));
        });
}

/// A mark that shows no point yet.
pub(super) fn blank_mark() -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            border: px(1).all(),
            ..default()
        },
        BackgroundColor(TEXT),
        BorderColor::all(INK),
        Visibility::Hidden,
        Pickable::IGNORE,
    )
}

/// One point to show.
pub(super) struct Point {
    pub(super) at: Vec2,
    pub(super) side: f32,
    pub(super) color: Color,
    corners: BorderRadius,
    /// Stays on the border of the small map when it is beyond it.
    is_kept: bool,
}

impl Point {
    /// Its mark, with the middle in a place of the frame.
    pub(super) fn node(&self, middle: Vec2) -> Node {
        let corner = middle - (self.side / 2.0).floor();
        Node {
            position_type: PositionType::Absolute,
            left: px(corner.x),
            top: px(corner.y),
            width: px(self.side),
            height: px(self.side),
            border: px(1).all(),
            border_radius: self.corners,
            ..default()
        }
    }

    fn square(at: Vec2, side: f32, color: Color) -> Self {
        Self {
            at,
            side,
            color,
            corners: BorderRadius::all(px(side / 5.0)),
            is_kept: false,
        }
    }

    fn round(at: Vec2, side: f32, color: Color) -> Self {
        Self {
            corners: BorderRadius::MAX,
            ..Self::square(at, side, color)
        }
    }
}

pub(super) type Seen<'w, 's> = Query<
    'w,
    's,
    (&'static ActorKind, &'static Position, Option<&'static Team>),
    (Without<LocalPlayer>, Without<Dead>, Without<Unseen>),
>;

fn update(
    map: Res<Map>,
    battle: Res<Battle>,
    pictures: Res<Pictures>,
    (companions, tracked, waypoint): (Res<Companions>, Res<Tracked>, Res<Waypoint>),
    player: Single<(&Position, Option<&Team>), With<LocalPlayer>>,
    (others, last): (Seen, Query<&Stragglers>),
    picture: Single<(&mut Node, &mut ImageNode), With<Picture>>,
    mut marks: Query<(&Mark, &mut Node, &mut BackgroundColor, &mut Visibility), Without<Picture>>,
) {
    let (me, own_team) = *player;
    let is_above = is_in_the_sky(me.0);
    let size = VIEW;
    // The island fits whole, the world moves under the player.
    let (area, image) = (Area::around(me.0), pictures.around(me.0));
    let (middle, zoom) = if is_above {
        (area.pixel(ISLAND.center), size.x / area.width())
    } else {
        (area.pixel(me.0), ZOOM)
    };
    let place = |ground: Vec2| ((area.pixel(ground) - middle) * zoom + size / 2.0).round();

    let (mut node, mut shown) = picture.into_inner();
    if shown.image != *image {
        shown.image = image.clone();
    }
    let corner = (size / 2.0 - middle * zoom).round();
    let wanted = Node {
        position_type: PositionType::Absolute,
        left: px(corner.x),
        top: px(corner.y),
        width: px(area.width() * zoom),
        height: px(area.width() * zoom / 2.0),
        ..default()
    };
    node.set_if_neq(wanted);

    let mut points = points(
        &map,
        &battle,
        &companions,
        me.0,
        own_team,
        (&others, &last),
        &waypoint,
    );
    let chosen = companions.0.iter().find(|companion| {
        tracked.name.as_ref() == Some(&companion.name) && Area::around(companion.position) == area
    });
    if let Some(chosen) = chosen {
        for point in points.iter_mut().filter(|it| it.at == chosen.position) {
            point.is_kept = true;
        }
    }
    // The nearest to the reader, ourselves, is drawn last.
    let skipped = points.len().saturating_sub(MARKS);
    for (mark, mut node, mut color, mut visibility) in &mut marks {
        let Some(point) = points.get(skipped + mark.0) else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        color.set_if_neq(BackgroundColor(point.color));
        let mut at = place(point.at);
        if point.is_kept {
            let margin = Vec2::splat(point.side / 2.0 + 1.0);
            at = at.clamp(margin, size - margin);
        }
        node.set_if_neq(point.node(at));
    }
}

/// From the least to the most important, because the last ones cover the others.
pub(super) fn points(
    map: &Map,
    battle: &Battle,
    companions: &Companions,
    me: Vec2,
    own_team: Option<&Team>,
    (others, last): (&Seen, &Query<&Stragglers>),
    waypoint: &Waypoint,
) -> Vec<Point> {
    /// The last enemies are told once a second: closer than this to one that is
    /// seen, it is the same.
    const SAME: f32 = 5.0;
    let mut points = Vec::new();
    if is_in_the_sky(me) {
        for team in Team::ALL {
            points.push(Point::square(team.base(), BASE_SIDE, team_color(team)));
        }
        for (tower, spot) in battle.towers.iter().zip(ISLAND.towers) {
            let color = match tower.owner {
                _ if tower.is_contested => GOLD,
                Some(team) => team_color(team),
                None => TEXT.darker(0.3),
            };
            points.push(Point::round(spot, TOWER_SIDE, color));
        }
    } else if Slot::at(me).is_none() {
        points.push(Point::square(map.arena.center, 12.0, RED));
        let crafters = map.city.iter().flat_map(City::npcs);
        points.extend(crafters.map(|(_, place)| Point::round(place, CRAFTER_SIDE, GOLD)));
    }
    let area = Area::around(me);
    // Only what the server already sends because it is near.
    for (kind, position, team) in others {
        // Alone one knows about everybody, on the other floors too.
        if !area.contains(position.0) {
            continue;
        }
        let is_companion = own_team.is_some() && team == own_team
            || companions
                .0
                .iter()
                .any(|companion| companion.position.distance(position.0) < 0.01);
        if is_companion || *kind == ActorKind::Dragon {
            continue;
        }
        let (side, color) = match (kind, team) {
            (_, Some(team)) => (6.0, team_color(*team)),
            (ActorKind::Player, None) => (6.0, Color::srgb_u8(255, 160, 60)),
            _ => (4.0, RED),
        };
        points.push(Point::square(position.0, side, color));
    }
    if let Some(here) = Storey::at(me) {
        // Where it is now, if it is near enough to know.
        let now = |at: Vec2| {
            others
                .iter()
                .filter(|(kind, ..)| **kind != ActorKind::Player)
                .map(|(_, position, _)| position.0)
                .filter(|position| position.distance(at) < SAME)
                .min_by(|a, b| a.distance(at).total_cmp(&b.distance(at)))
                .unwrap_or(at)
        };
        let last = last
            .iter()
            .flat_map(|last| last.0.iter().copied())
            .filter(|at| Storey::at(*at) == Some(here));
        points.extend(last.map(|at| Point {
            is_kept: true,
            ..Point::round(now(at), LAST_SIDE, RED)
        }));
    }
    let friend = own_team.map_or(GREEN, |team| team_color(*team).lighter(0.2));
    for companion in &companions.0 {
        let color = if companion.health > 0.0 {
            friend
        } else {
            TEXT.darker(0.5)
        };
        points.push(Point::square(companion.position, 7.0, color));
    }
    points.extend(waypoint.0.map(|at| Point {
        is_kept: true,
        ..Point::round(at, 11.0, BUFF)
    }));
    points.push(Point::square(me, 8.0, Color::WHITE));
    points
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_map_is_turned_like_the_screen() {
        for area in [WORLD, SKY] {
            let point = area.from + Vec2::new(10.0, 30.0);
            assert!(area.ground(area.pixel(point)).distance(point) < 1e-3);
            assert!(area.ground_at(area.part(point)).distance(point) < 1e-3);
            // The corners touch the borders of the picture.
            let far = area.pixel(area.from + area.side);
            assert_eq!(far, Vec2::new(area.width() / 2.0, area.width() / 2.0));
            assert_eq!(area.pixel(area.from + Vec2::Y * area.side).x, 0.0);
        }
    }
}
