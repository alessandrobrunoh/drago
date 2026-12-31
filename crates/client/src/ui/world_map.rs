//! The map of the whole world, opened with N. The picture and the marks are
//! those of the small one: here one can look closer and move around.
//!
//! The game goes on behind it, so spells and clicks are off: they would go
//! where nobody can see. See `input::use_spells`.

use bevy::{
    input::{InputSystems, mouse::AccumulatedMouseScroll},
    prelude::*,
    window::PrimaryWindow,
};

use super::{
    GOLD, INK, SLOT, TEXT,
    chat::is_not_writing,
    inventory::{self, InventoryWindow},
    label,
    lobby::is_waiting,
    minimap::{Area, MARKS, Pictures, Seen, WORLD, blank_mark, points},
    panel, set_text,
    settings::SettingsWindow,
    shown, stats,
    style::{INNER, RIM, heading, rim},
    text_button,
    waypoint::Waypoint,
};
use crate::{
    actors::{ActorKind, Position},
    battle::{Battle, Queued, Team},
    dungeons::Stragglers,
    input::notches,
    items::{chest::AtChest, crafting::AtCrafter, sack::AtSack},
    keys::{Action, KeyText},
    online::LocalPlayer,
    render::{DrawSet, atlas::Atlas},
    settings::Settings,
    social::Companions,
    state::AppState,
    world::{
        city::City,
        grid::{Map, tile_of},
    },
};

/// How much closer than the whole world one can look.
const CLOSEST: f32 = 8.0;
/// One notch of the wheel.
const NOTCH: f32 = 1.25;
/// How close the map goes to show the player.
const ON_ME: f32 = 4.0;
/// From this close the crafters are far enough from each other to be named.
const NAMES_CRAFTERS: f32 = 4.0;
/// Names shown at most.
const NAMES: usize = 24;
const NAME_WIDTH: f32 = 260.0;
/// A click this close to the waypoint takes it away.
const NEAR_MARK: f32 = 12.0;
/// Space of the screen kept around the picture: margins, title and help.
const AROUND: Vec2 = Vec2::new(64.0, 130.0);

/// Part of the picture in the frame. Both are twice as wide as tall, and
/// lengths are parts of theirs: a half is the middle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub middle: Vec2,
    /// One shows everything.
    pub zoom: f32,
}

impl Default for View {
    fn default() -> Self {
        Self {
            middle: Vec2::splat(0.5),
            zoom: 1.0,
        }
    }
}

impl View {
    /// Where a point of the picture is in the frame, from its corner.
    fn place(self, point: Vec2) -> Vec2 {
        (point - self.middle) * self.zoom + 0.5
    }

    /// The point of the picture at a place of the frame.
    fn point(self, spot: Vec2) -> Vec2 {
        self.middle + (spot - 0.5) / self.zoom
    }

    /// Closer, or farther below one. What is under `spot`, a place of the
    /// frame, does not move.
    fn closer(self, times: f32, spot: Vec2) -> Self {
        let away = spot - 0.5;
        let point = self.point(spot);
        let zoom = (self.zoom * times).clamp(1.0, CLOSEST);
        Self {
            middle: point - away / zoom,
            zoom,
        }
        .inside()
    }

    /// The picture follows a hand that moves by a part of the frame.
    fn dragged(self, by: Vec2) -> Self {
        Self {
            middle: self.middle - by / self.zoom,
            ..self
        }
        .inside()
    }

    /// Nothing past the borders of the picture.
    fn inside(self) -> Self {
        let half = Vec2::splat(0.5 / self.zoom);
        Self {
            middle: self.middle.clamp(half, 1.0 - half),
            ..self
        }
    }
}

#[derive(Resource, Default, Debug)]
pub struct WorldMap {
    pub is_open: bool,
    pub view: View,
    /// The island of the battles and the dungeons have a picture of their own.
    area: Area,
}

/// Root of the window. It covers the screen, to keep the mouse from the game.
#[derive(Component)]
struct Screen;
#[derive(Component)]
struct Frame;
#[derive(Component)]
struct Picture;
#[derive(Component)]
struct Mark(usize);
#[derive(Component)]
struct Name(usize);

pub struct WorldMapPlugin;

impl Plugin for WorldMapPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WorldMap>()
            .add_systems(
                PreUpdate,
                close
                    .after(InputSystems)
                    // It covers them, so it goes first.
                    .before(stats::close)
                    .run_if(in_state(AppState::Playing))
                    .run_if(is_not_writing),
            )
            .add_systems(
                Update,
                (
                    use_key
                        .before(DrawSet::Input)
                        .run_if(is_not_writing)
                        .run_if(not(is_waiting))
                        .run_if(|window: Res<SettingsWindow>| !window.is_open),
                    (make_room, change_picture, use_wheel, display, update)
                        .chain()
                        .after(DrawSet::Input)
                        .after(inventory::use_keys),
                )
                    .run_if(in_state(AppState::Playing)),
            )
            .add_systems(OnExit(AppState::Playing), forget);
    }
}

fn forget(mut window: ResMut<WorldMap>) {
    window.is_open = false;
}

fn close(mut keys: ResMut<ButtonInput<KeyCode>>, mut window: ResMut<WorldMap>) {
    // The same press must not close the inventory or open settings.
    if window.is_open && keys.clear_just_pressed(KeyCode::Escape) {
        window.is_open = false;
    }
}

fn use_key(keys: Res<ButtonInput<KeyCode>>, settings: Res<Settings>, mut window: ResMut<WorldMap>) {
    if keys.just_pressed(settings.keys.of(Action::Map)) {
        window.is_open = !window.is_open;
        window.view = View::default();
    }
}

type Visiting = Or<(
    Added<AtChest>,
    Added<AtCrafter>,
    Added<AtSack>,
    With<Queued>,
)>;

/// What opens after the map must be seen.
fn make_room(
    inventory: Res<InventoryWindow>,
    visiting: Query<(), (With<LocalPlayer>, Visiting)>,
    mut window: ResMut<WorldMap>,
) {
    let is_new = inventory.is_open && inventory.is_changed();
    if window.is_open && (is_new || !visiting.is_empty()) {
        window.is_open = false;
    }
}

/// Who goes to a battle or into a dungeon, or comes back, starts again from the
/// whole picture.
fn change_picture(player: Single<&Position, With<LocalPlayer>>, mut window: ResMut<WorldMap>) {
    let area = Area::around(player.0);
    if window.area != area {
        window.area = area;
        window.view = View::default();
    }
}

fn use_wheel(
    scroll: Res<AccumulatedMouseScroll>,
    settings: Res<SettingsWindow>,
    screen: Single<&Window, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    frame: Option<Single<(&ComputedNode, &UiGlobalTransform), With<Frame>>>,
    mut window: ResMut<WorldMap>,
) {
    let turned = notches(&scroll);
    if turned == 0.0 || settings.is_open {
        return;
    }
    let Some(frame) = frame else {
        return;
    };
    let (node, transform) = *frame;
    let size = node.size() * node.inverse_scale_factor();
    let middle = transform.translation * node.inverse_scale_factor();
    let mouse = screen
        .cursor_position()
        .map_or(middle, |mouse| mouse / scale.0);
    // From outside the frame it is as if the mouse were on its border.
    let spot = ((mouse - middle) / size + 0.5).clamp(Vec2::ZERO, Vec2::ONE);
    window.view = window.view.closer(NOTCH.powf(turned), spot);
}

fn drag(
    drag: On<PointerDrag>,
    scale: Res<UiScale>,
    frame: Single<&ComputedNode, With<Frame>>,
    mut window: ResMut<WorldMap>,
) {
    if drag.button == PointerButton::Primary {
        let size = frame.size() * frame.inverse_scale_factor();
        window.view = window.view.dragged(drag.delta / scale.0 / size);
    }
}

/// The right button puts the waypoint, or takes it away from there.
fn mark(
    click: On<PointerClick>,
    map: Res<Map>,
    scale: Res<UiScale>,
    frame: Single<(&ComputedNode, &UiGlobalTransform), With<Frame>>,
    window: Res<WorldMap>,
    mut waypoint: ResMut<Waypoint>,
) {
    if click.button != PointerButton::Secondary {
        return;
    }
    let (node, transform) = *frame;
    let inverse = node.inverse_scale_factor();
    let size = node.size() * inverse;
    let corner = transform.translation * inverse - size / 2.0;
    let mouse = click.pointer.position / scale.0 - corner;
    let place = |ground: Vec2| window.view.place(window.area.part(ground)) * size;
    if waypoint
        .0
        .is_some_and(|at| place(at).distance(mouse) <= NEAR_MARK)
    {
        waypoint.0 = None;
        return;
    }
    let ground = window.area.ground_at(window.view.point(mouse / size));
    if map
        .tile(tile_of(ground))
        .is_some_and(|tile| !tile.is_void())
    {
        waypoint.0 = Some(ground);
    }
}

fn show_me(
    _: On<PointerClick>,
    player: Single<&Position, With<LocalPlayer>>,
    mut window: ResMut<WorldMap>,
) {
    window.view = View {
        middle: window.area.part(player.0),
        zoom: window.view.zoom.max(ON_ME),
    }
    .inside();
}

fn display(
    mut commands: Commands,
    window: Res<WorldMap>,
    atlas: Res<Atlas>,
    drawn: Query<Entity, With<Screen>>,
) {
    if window.is_open != drawn.is_empty() {
        return;
    }
    for entity in &drawn {
        commands.entity(entity).despawn();
    }
    if !window.is_open {
        return;
    }
    commands
        .spawn((
            Screen,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(INK.with_alpha(0.5)),
            // Over the statistics, under the invitations.
            GlobalZIndex(3),
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|screen| {
            screen
                .spawn(panel(Node {
                    padding: px(10).all(),
                    ..default()
                }))
                .with_children(|panel| {
                    spawn_header(panel, &atlas);
                    spawn_frame(panel, &atlas);
                    let help = KeyText::new(|keys| {
                        format!(
                            "Rotella: ingrandisce     Trascina: sposta     \
                             Clic destro: segnaposto     {} o Esc: chiude",
                            keys.label(Action::Map)
                        )
                    });
                    panel.spawn((
                        help,
                        label(&atlas, "", 18.0, TEXT),
                        TextLayout::justify(Justify::Center),
                    ));
                });
        });
}

fn spawn_header(panel: &mut ChildSpawnerCommands, atlas: &Atlas) {
    panel
        .spawn((
            Node {
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|header| {
            header
                .spawn((
                    Node {
                        width: px(200),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_child(heading(atlas, "Mappa"));
            header
                .spawn((
                    Node {
                        column_gap: px(10),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|buttons| {
                    text_button(buttons, atlas, "Su di me", SLOT).observe(show_me);
                    text_button(buttons, atlas, "X", SLOT).observe(
                        |_: On<PointerClick>, mut window: ResMut<WorldMap>| {
                            window.is_open = false;
                        },
                    );
                });
        });
}

fn spawn_frame(panel: &mut ChildSpawnerCommands, atlas: &Atlas) {
    let holder = Node {
        align_self: AlignSelf::Center,
        ..default()
    };
    panel
        .spawn((holder, Pickable::IGNORE))
        .with_children(|holder| {
            spawn_map(holder, atlas);
            holder.spawn(rim(RIM));
        });
}

fn spawn_map(holder: &mut ChildSpawnerCommands, atlas: &Atlas) {
    let mut frame = holder.spawn((
        Frame,
        Node {
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(INK),
    ));
    frame.observe(drag).observe(mark).with_children(|frame| {
        frame.spawn((
            Picture,
            Node {
                position_type: PositionType::Absolute,
                ..default()
            },
            ImageNode {
                image_mode: NodeImageMode::Stretch,
                ..default()
            },
            Pickable::IGNORE,
        ));
        for index in 0..MARKS {
            frame.spawn((Mark(index), blank_mark()));
        }
        for index in 0..NAMES {
            frame
                .spawn((
                    Name(index),
                    Node {
                        position_type: PositionType::Absolute,
                        width: px(NAME_WIDTH),
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    Visibility::Hidden,
                    Pickable::IGNORE,
                ))
                .with_child((
                    label(atlas, "", 21.0, TEXT),
                    Node {
                        padding: px(6).horizontal(),
                        border_radius: INNER,
                        ..default()
                    },
                    BackgroundColor(INK.with_alpha(0.9)),
                ));
        }
    });
}

/// A name under a point.
struct Title {
    text: String,
    at: Vec2,
    color: Color,
}

/// From the most to the least important: the last ones are the first to go.
fn titles(map: &Map, companions: &Companions, area: Area, zoom: f32) -> Vec<Title> {
    let mut titles: Vec<Title> = companions
        .0
        .iter()
        .map(|companion| Title {
            text: companion.name.clone(),
            at: companion.position,
            color: TEXT,
        })
        .collect();
    if area != WORLD {
        return titles;
    }
    let mut place = |text: &str, at: Vec2, color: Color| {
        titles.push(Title {
            text: text.to_owned(),
            at,
            color,
        });
    };
    place(ActorKind::Dragon.def().name, map.arena.center, GOLD);
    if zoom < NAMES_CRAFTERS {
        if let Some(city) = map.city {
            place("Città", city.center, GOLD);
        }
    } else {
        for (npc, at) in map.city.iter().flat_map(City::npcs) {
            place(npc.def().name, at, GOLD);
        }
    }
    titles
}

/// What does not depend on who is near.
type Known<'w> = (
    Res<'w, Map>,
    Res<'w, Battle>,
    Res<'w, Companions>,
    Res<'w, Waypoint>,
);

fn update(
    (map, battle, companions, waypoint): Known,
    pictures: Res<Pictures>,
    window: Res<WorldMap>,
    screen: Single<&Window, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    player: Single<(&Position, Option<&Team>), With<LocalPlayer>>,
    (others, last): (Seen, Query<&Stragglers>),
    frame: Single<&mut Node, With<Frame>>,
    picture: Single<(&mut Node, &mut ImageNode), (With<Picture>, Without<Frame>)>,
    mut marks: Query<
        (&Mark, &mut Node, &mut BackgroundColor, &mut Visibility),
        (Without<Picture>, Without<Frame>),
    >,
    mut names: Query<
        (&Name, &mut Node, &mut Visibility, &Children),
        (Without<Mark>, Without<Picture>, Without<Frame>),
    >,
    mut texts: Query<(&mut Text, &mut TextColor)>,
) {
    let (me, own_team) = *player;
    // As large as the screen allows, and twice as wide as tall.
    let room = screen.size() / scale.0 - AROUND;
    let height = room.y.min(room.x / 2.0).max(1.0).floor();
    let size = Vec2::new(height * 2.0, height);
    let mut node = frame.into_inner();
    if node.height != px(size.y) {
        node.width = px(size.x);
        node.height = px(size.y);
    }

    let (area, image) = (window.area, pictures.around(me.0));
    let view = window.view;
    let (mut node, mut picture) = picture.into_inner();
    if picture.image != *image {
        picture.image = image.clone();
    }
    let corner = (view.place(Vec2::ZERO) * size).round();
    node.set_if_neq(Node {
        position_type: PositionType::Absolute,
        left: px(corner.x),
        top: px(corner.y),
        width: px(size.x * view.zoom),
        height: px(size.y * view.zoom),
        ..default()
    });

    let place = |ground: Vec2| (view.place(area.part(ground)) * size).round();
    let points = points(
        &map,
        &battle,
        &companions,
        me.0,
        own_team,
        (&others, &last),
        &waypoint,
    );
    let skipped = points.len().saturating_sub(MARKS);
    for (mark, mut node, mut color, mut visibility) in &mut marks {
        let point = points.get(skipped + mark.0);
        visibility.set_if_neq(shown(point.is_some()));
        if let Some(point) = point {
            color.set_if_neq(BackgroundColor(point.color));
            node.set_if_neq(point.node(place(point.at)));
        }
    }

    let titles = titles(&map, &companions, area, view.zoom);
    for (name, mut node, mut visibility, children) in &mut names {
        let title = titles.get(name.0);
        visibility.set_if_neq(shown(title.is_some()));
        let Some(title) = title else {
            continue;
        };
        let at = place(title.at);
        let (left, top) = (px(at.x - NAME_WIDTH / 2.0), px(at.y + 6.0));
        if node.left != left || node.top != top {
            node.left = left;
            node.top = top;
        }
        for child in children {
            if let Ok((mut text, mut color)) = texts.get_mut(*child) {
                set_text(&mut text, title.text.clone());
                color.set_if_neq(TextColor(title.color));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_under_the_mouse_stays_there() {
        let view = View::default().closer(3.0, Vec2::new(0.4, 0.6));
        for (times, spot) in [
            (1.5, Vec2::new(0.3, 0.7)),
            (0.9, Vec2::new(0.5, 0.5)),
            (2.0, Vec2::new(0.8, 0.1)),
        ] {
            let point = view.point(spot);
            let closer = view.closer(times, spot);
            assert!((closer.zoom - view.zoom * times).abs() < 1e-4);
            assert!(closer.place(point).distance(spot) < 1e-4, "{times}");
        }
    }

    #[test]
    fn the_zoom_stops_at_both_ends() {
        let corner = Vec2::new(0.1, 0.9);
        let closest = View::default().closer(1000.0, corner);
        assert_eq!(closest.zoom, CLOSEST);
        assert_eq!(closest.closer(0.0001, corner), View::default());
    }

    #[test]
    fn the_picture_always_fills_the_frame() {
        let mut view = View::default().closer(4.0, Vec2::splat(0.5));
        for by in [Vec2::splat(50.0), Vec2::new(-90.0, 3.0), Vec2::NEG_Y * 70.0] {
            view = view.dragged(by);
            let (from, to) = (view.place(Vec2::ZERO), view.place(Vec2::ONE));
            assert!(from.max_element() <= 1e-4, "{from}");
            assert!(to.min_element() >= 1.0 - 1e-4, "{to}");
        }
        // Seen whole there is nowhere to go.
        let whole = View::default();
        assert_eq!(whole.dragged(Vec2::splat(0.3)), whole);
    }

    #[test]
    fn the_picture_follows_the_hand() {
        let view = View::default().closer(4.0, Vec2::splat(0.5));
        let point = Vec2::splat(0.5);
        let by = Vec2::new(0.2, -0.1);
        let moved = view.dragged(by).place(point) - view.place(point);
        assert!(moved.distance(by) < 1e-4);
    }
}
