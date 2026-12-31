//! Ground and scenery around the player, created and removed one chunk at a time.

use bevy::{platform::collections::HashSet, prelude::*, sprite::Anchor};
use drago_rules::gathering::Deposit;

use super::{
    Closeness, DrawSet,
    atlas::{Atlas, Frame, Sheet},
    city,
    cover::Cover,
    dungeons, frames,
    scene::{
        ground::{GroundPaintHandle, light, mesh},
        props::{self, Flat, Statue},
    },
    standing,
};
use crate::{
    actors::Position,
    config::{ACTIVE_CHUNK_RADIUS, CHUNK_SIZE, MAP_SEED},
    items::catalog::Source,
    online::LocalPlayer,
    siege::{Plot, SlotKind},
    state::AppState,
    world::{
        chunks::chunks_around,
        grid::{Map, Prop, Tile, chunk_of, tile_center},
        random::cell,
    },
};

/// Everything drawn for one chunk.
#[derive(Component)]
pub(super) struct InChunk(pub(super) IVec2);

/// The ground of a chunk.
#[derive(Component)]
struct Land;

/// What is drawn for one tile alone.
#[derive(Component)]
struct OnTile(IVec2);

/// Trees and rocks drawn without anything left to gather.
#[derive(Resource, Default)]
struct Exhausted(HashSet<IVec2>);

pub struct GroundPlugin;

impl Plugin for GroundPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Exhausted>().add_systems(
            Update,
            (redraw_walls, redraw_deposits, update_chunks)
                .chain()
                .in_set(DrawSet::Dress),
        );
    }
}

fn update_chunks(
    mut commands: Commands,
    map: Res<Map>,
    atlas: Res<Atlas>,
    exhausted: Res<Exhausted>,
    player: Single<&Position, With<LocalPlayer>>,
    paint: Res<GroundPaintHandle>,
    mut meshes: ResMut<Assets<Mesh>>,
    drawn: Query<(Entity, &InChunk)>,
    closeness: Res<Closeness>,
    mut last: Local<Option<(IVec2, i32)>>,
) {
    let center = chunk_of(player.0);
    let mut radius = ACTIVE_CHUNK_RADIUS + i32::from(closeness.is_far());
    // What is drawn stays until the player walks away: the wheel often turns back.
    if let Some((before, reach)) = *last
        && before == center
        && !drawn.is_empty()
    {
        radius = radius.max(reach);
    }
    if *last == Some((center, radius)) && !drawn.is_empty() {
        return;
    }
    *last = Some((center, radius));
    let wanted: HashSet<IVec2> = chunks_around(center, radius).collect();
    let mut present = HashSet::new();
    for (entity, chunk) in &drawn {
        if wanted.contains(&chunk.0) {
            present.insert(chunk.0);
        } else {
            commands.entity(entity).despawn();
        }
    }
    let scenery = Scenery {
        map: &map,
        exhausted: &exhausted.0,
    };
    for &chunk in wanted.difference(&present) {
        let tiles = tiles_of(&map, chunk);
        scenery.furnish(&mut commands, &atlas, chunk, &tiles);
        city::furnish(&mut commands, &map, &atlas, chunk, &tiles);
        if let Some(mesh) = mesh(&map, &tiles) {
            commands.spawn((
                InChunk(chunk),
                Land,
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(paint.0.clone()),
                DespawnOnExit(AppState::Playing),
            ));
        }
    }
}

/// Draws the walls that rise and removes those that fall on the plot of the
/// territory, the only place where the map changes. The map is what is followed:
/// what is remembered here is only what was last drawn.
fn redraw_walls(
    mut commands: Commands,
    map: Res<Map>,
    atlas: Res<Atlas>,
    exhausted: Res<Exhausted>,
    grounds: Query<&InChunk, With<Land>>,
    drawn: Query<(Entity, &OnTile)>,
    mut walls: Local<HashSet<IVec2>>,
) {
    let Some(plot) = map.plot else {
        return;
    };
    let now: HashSet<IVec2> = (0..Plot::slots().len())
        .flat_map(|slot| plot.tiles(slot))
        .filter(|at| map.tile(*at).is_some_and(Tile::is_wall))
        .collect();
    if now == *walls {
        return;
    }
    // A wall also changes how those next to it join.
    let changed: HashSet<IVec2> = now
        .symmetric_difference(&walls)
        .flat_map(|&at| {
            [IVec2::ZERO, IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y].map(|side| at + side)
        })
        .collect();
    *walls = now;
    redraw(
        &mut commands,
        &map,
        &atlas,
        &exhausted,
        &grounds,
        &drawn,
        &changed,
    );
}

/// Draws again the trees and the rocks whose last piece was taken, and those that
/// are full again.
fn redraw_deposits(
    mut commands: Commands,
    map: Res<Map>,
    atlas: Res<Atlas>,
    deposits: Query<&Deposit>,
    mut exhausted: ResMut<Exhausted>,
    grounds: Query<&InChunk, With<Land>>,
    drawn: Query<(Entity, &OnTile)>,
) {
    let now: HashSet<IVec2> = deposits
        .iter()
        .filter(|deposit| deposit.left == 0)
        .map(|deposit| deposit.at)
        .collect();
    if now == exhausted.0 {
        return;
    }
    let changed: HashSet<IVec2> = now.symmetric_difference(&exhausted.0).copied().collect();
    exhausted.0 = now;
    redraw(
        &mut commands,
        &map,
        &atlas,
        &exhausted,
        &grounds,
        &drawn,
        &changed,
    );
}

/// Makes again what stands on some tiles. The chunks that are not drawn will be
/// drawn from the map as it is.
fn redraw(
    commands: &mut Commands,
    map: &Map,
    atlas: &Atlas,
    exhausted: &Exhausted,
    grounds: &Query<&InChunk, With<Land>>,
    drawn: &Query<(Entity, &OnTile)>,
    changed: &HashSet<IVec2>,
) {
    for (entity, _) in drawn.iter().filter(|(_, on)| changed.contains(&on.0)) {
        commands.entity(entity).despawn();
    }
    let chunks: HashSet<IVec2> = grounds.iter().map(|chunk| chunk.0).collect();
    let scenery = Scenery {
        map,
        exhausted: &exhausted.0,
    };
    for &at in changed {
        let chunk = chunk_of(tile_center(at));
        if chunks.contains(&chunk)
            && let Some(tile) = map.tile(at)
        {
            scenery.furnish(commands, atlas, chunk, &[(at, tile)]);
        }
    }
}

/// From the farthest to the nearest. The void is there only next to the ground,
/// which can reach a little into it.
fn tiles_of(map: &Map, chunk: IVec2) -> Vec<(IVec2, Tile)> {
    let size = CHUNK_SIZE as i32;
    let is_land = |at: IVec2| map.tile(at).is_some_and(|tile| !tile.is_void());
    let is_near_land =
        |at: IVec2| (-1..=1).any(|y| (-1..=1).any(|x| is_land(at + IVec2::new(x, y))));
    (0..size)
        .flat_map(|y| (0..size).map(move |x| chunk * size + IVec2::new(x, y)))
        .filter_map(|at| Some((at, map.tile(at)?)))
        .filter(|(at, tile)| !tile.is_void() || is_near_land(*at))
        .collect()
}

/// The map as it is now, with what was gathered to the last piece.
struct Scenery<'a> {
    map: &'a Map,
    exhausted: &'a HashSet<IVec2>,
}

impl Scenery<'_> {
    /// Creates what stands and lies on some tiles.
    fn furnish(
        &self,
        commands: &mut Commands,
        atlas: &Atlas,
        chunk: IVec2,
        tiles: &[(IVec2, Tile)],
    ) {
        for &(at, tile) in tiles {
            let statues = self.statues(at, tile);
            if let Some((picture, cover)) = self.picture(atlas, at, tile) {
                let mut entity = commands.spawn((
                    InChunk(chunk),
                    OnTile(at),
                    picture,
                    cover,
                    DespawnOnExit(AppState::Playing),
                ));
                if let Some((statue, _)) = statues.first() {
                    entity.insert(Flat(statue.0));
                }
            }
            for statue in statues {
                commands.spawn((
                    InChunk(chunk),
                    OnTile(at),
                    statue,
                    DespawnOnExit(AppState::Playing),
                ));
            }
        }
    }

    /// The models on a tile.
    fn statues(&self, at: IVec2, tile: Tile) -> Vec<(Statue, Transform)> {
        let map = self.map;
        if tile.is_wall() {
            let model = dungeons::wall_models(at).unwrap_or(if self.is_gate(at) {
                ["gate-post", "gate-arm"]
            } else {
                ["ruin-post", "ruin-arm"]
            });
            let goes_on = |next: IVec2| map.tile(next).is_some_and(Tile::is_wall);
            return props::wall(map, at, model, goes_on);
        }
        let Some(prop) = tile.prop() else {
            return Vec::new();
        };
        let spot = prop_spot(at, prop);
        // Nothing grows across an edge.
        if lies_flat(prop) && !map.is_whole(spot, 0.3) {
            return Vec::new();
        }
        if let Some(model) = dungeons::furniture_model(at, prop) {
            // Rooms are set along their walls.
            let is_turned = cell(MAP_SEED ^ 34, at.x, at.y) > 0.5;
            return vec![(Statue(model), props::facing(map, spot, is_turned))];
        }
        let is_exhausted = self.exhausted.contains(&at);
        props::on_tile(map, at, tile, spot, map.vein(at), is_exhausted)
            .into_iter()
            .collect()
    }

    /// A gate of the territory is of wood, unlike the walls.
    fn is_gate(&self, at: IVec2) -> bool {
        self.map
            .plot
            .and_then(|plot| plot.slot_at(at))
            .is_some_and(|slot| Plot::slots()[slot].kind == SlotKind::Gate)
    }

    /// The picture of a tree or a rock. They show what they give. Those that give
    /// nothing, as around the arena, look as if they were of the first tier.
    fn frame(&self, at: IVec2, tile: Tile, prop: Prop) -> &'static Frame {
        /// Row of [`frames::RAW`] with what is left of a rock.
        const RUBBLE: usize = 7;
        let usual = |prop: Prop| {
            dungeons::furniture(at, prop, tile.variant())
                .unwrap_or(&frames::PROPS[prop as usize][tile.variant()])
        };
        let raw = |row: usize| &frames::RAW[row][tile.variant()];
        if self.map.is_giant(at) {
            return &frames::GIANTS[prop as usize][tile.variant()];
        }
        let Some(vein) = self.map.vein(at) else {
            return usual(prop);
        };
        let is_exhausted = self.exhausted.contains(&at);
        let tier = usize::from(vein.tier);
        match vein.source {
            Source::Wood if is_exhausted => usual(Prop::Stump),
            Source::Stone | Source::Ore if is_exhausted => raw(RUBBLE),
            Source::Wood if tier > 1 && prop == Prop::Oak => raw(0),
            Source::Wood if tier > 1 && prop == Prop::Birch => raw(1),
            Source::Stone if tier > 1 => raw(tier),
            Source::Ore => raw(3 + tier),
            Source::Wood | Source::Stone => usual(prop),
        }
    }

    /// The flat picture of what characters can walk behind on a tile, for as long
    /// as there is no model of it.
    fn picture(
        &self,
        atlas: &Atlas,
        at: IVec2,
        tile: Tile,
    ) -> Option<((Sprite, Anchor, Transform), Cover)> {
        let (frame, spot) = match tile.prop() {
            _ if tile.is_wall() => {
                let frame = if self.is_gate(at) {
                    &frames::PALISADE[0][tile.variant()]
                } else {
                    ruin(self.map, at, tile)
                };
                (frame, tile_center(at))
            }
            Some(prop) if !lies_flat(prop) => (self.frame(at, tile, prop), prop_spot(at, prop)),
            _ => return None,
        };
        let (mut sprite, anchor) = atlas.sprite(Sheet::Environment, frame);
        let light = light(at, tile.height().into());
        sprite.color = Color::srgb(light, light, light);
        let place = standing(self.map, spot);
        let cover = Cover {
            bounds: frame.bounds(place.translation.truncate()),
            depth: place.translation.z,
        };
        Some(((sprite, anchor, place), cover))
    }
}

/// Piece of a wall that joins those on the tiles next to it.
fn ruin(map: &Map, at: IVec2, tile: Tile) -> &'static Frame {
    let joins = [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y]
        .into_iter()
        .enumerate()
        .filter(|(_, side)| map.tile(at + side).is_some_and(Tile::is_wall))
        .map(|(bit, _)| 1 << bit)
        .sum::<usize>();
    dungeons::wall(at, joins, tile.variant()).unwrap_or(&frames::RUINS[joins][tile.variant()])
}

/// Slightly off the middle of the tile, so that rows are not visible.
pub(super) fn prop_spot(at: IVec2, prop: Prop) -> Vec2 {
    let reach = if prop.blocks() { 0.24 } else { 0.7 };
    let shift = Vec2::new(
        cell(MAP_SEED ^ 11, at.x, at.y) - 0.5,
        cell(MAP_SEED ^ 12, at.x, at.y) - 0.5,
    );
    tile_center(at) + shift * reach
}

/// Whether characters always walk over it, never behind it.
fn lies_flat(prop: Prop) -> bool {
    matches!(
        prop,
        Prop::Flowers | Prop::Grass | Prop::Mushrooms | Prop::Pebbles | Prop::Bones
    )
}
