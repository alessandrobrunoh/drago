//! Watching a battle, or playing in it: who the camera follows, where it looks,
//! the keys and the pace of time.
//!
//! Who watches is a character with no body: nothing draws it, hits it or counts
//! it, but the camera, the ground and the sounds follow it.

use bevy::{
    camera::visibility::VisibilitySystems,
    input::{
        keyboard::{Key, KeyboardInput},
        mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll},
    },
    prelude::*,
    window::PrimaryWindow,
};
use bevy_replicon::prelude::ClientId;
use drago_clash::{
    Clash,
    army::Army,
    battle,
    field::Field,
    roster::{self, Role},
    tally::Tally,
};
use drago_client::{
    actors::{Faction, Player, Position},
    battle::Team,
    input::notches,
    items::inventory::Inventory,
    net::Controller,
    online::LocalPlayer,
    render::{Closeness, DrawSet, Drawn, Reach, Zoom},
    state::AppState,
    world::grid::Map,
};

use crate::panel::Overlay;

/// How much of the world fits on the screen, from the closest.
const VIEWS: [Vec2; 4] = [
    Vec2::new(427.0, 240.0),
    Vec2::new(640.0, 360.0),
    Vec2::new(853.0, 480.0),
    Vec2::new(1280.0, 720.0),
];
const SPEEDS: [f32; 4] = [0.25, 0.5, 1.0, 2.0];
/// Pace of the slow motion that opens an engage, its length and the rest after it.
const SLOW: f32 = 0.4;
const SLOW_FOR: f32 = 1.5;
const SLOW_REST: f32 = 8.0;
/// How fast the director turns to what happens: higher is stiffer.
const TURN: f32 = 1.8;
/// Tiles each second of the camera moved by hand.
const PAN: f32 = 16.0;
/// Seconds that the director stays on one engage at least.
const STAY: f32 = 4.0;

/// Screen pixels for each art pixel before the wheel, as the game counts them.
fn usual_pixels(window: Vec2) -> f32 {
    (window.y / 270.0).ceil().max(1.0)
}

/// Asks for another battle, in place of this one.
#[derive(Resource, Clone, Copy, Debug)]
pub struct Restart(pub Clash);

/// The one who only watches.
#[derive(Component)]
pub struct Spectator;

/// How the battle is shown. All times are real seconds.
#[derive(Resource)]
pub struct Watching {
    pub plays: bool,
    pub is_manual: bool,
    pub is_paused: bool,
    speed: usize,
    pub slows: bool,
    slow_until: f32,
    pub hides_panel: bool,
    /// Steps of the wheel away from the view made for the size.
    wheel: i32,
    look: Vec2,
    /// The engage the director is on, and since when.
    followed: Option<(usize, f32)>,
    seen_engages: usize,
}

impl Watching {
    pub fn new(plays: bool, slows: bool) -> Self {
        Self {
            plays,
            is_manual: false,
            is_paused: false,
            speed: 2,
            slows,
            slow_until: 0.0,
            hides_panel: false,
            wheel: 0,
            look: Vec2::ZERO,
            followed: None,
            seen_engages: 0,
        }
    }

    pub fn speed(&self) -> f32 {
        SPEEDS[self.speed]
    }
}

pub struct WatchPlugin;

impl Plugin for WatchPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PreUpdate,
            (
                (keys, restart)
                    .chain()
                    .after(bevy::input::InputSystems)
                    .run_if(in_state(AppState::Playing)),
                (pace, frame).run_if(in_state(AppState::Playing)),
            )
                .chain(),
        )
        .add_systems(Update, direct.in_set(DrawSet::Dress))
        .add_systems(
            PostUpdate,
            hide_interface.before(VisibilitySystems::VisibilityPropagate),
        );
    }
}

fn keys(
    mut commands: Commands,
    mut pressed: MessageReader<KeyboardInput>,
    mut held: ResMut<ButtonInput<KeyCode>>,
    mut watching: ResMut<Watching>,
    clash: Option<Res<Clash>>,
    mut exit: MessageWriter<AppExit>,
) {
    let Some(clash) = clash else {
        pressed.clear();
        return;
    };
    let next = |size| Restart(clash.again(size, clash.seed));
    for press in pressed.read() {
        if !press.state.is_pressed() || press.repeat {
            continue;
        }
        // Who plays keeps every key of the game but these two.
        if watching.plays {
            match press.key_code {
                KeyCode::F1 => {
                    watching.plays = false;
                    commands.insert_resource(next(clash.size));
                }
                KeyCode::F5 => commands.insert_resource(next(clash.size)),
                _ => {}
            }
            continue;
        }
        let typed = match &press.logical_key {
            Key::Character(text) => text.as_str(),
            _ => "",
        };
        match press.key_code {
            KeyCode::Digit1 => commands.insert_resource(next(20)),
            KeyCode::Digit2 => commands.insert_resource(next(50)),
            KeyCode::Digit3 => commands.insert_resource(next(100)),
            KeyCode::KeyR => {
                commands.insert_resource(Restart(clash.again(clash.size, clash.seed + 1)));
            }
            KeyCode::Space => watching.is_paused = !watching.is_paused,
            KeyCode::KeyC => {
                watching.is_manual = false;
                watching.wheel = 0;
            }
            KeyCode::KeyH => watching.hides_panel = !watching.hides_panel,
            KeyCode::KeyM => watching.slows = !watching.slows,
            KeyCode::KeyG if clash.clock < clash.lineup => {
                watching.plays = true;
                commands.insert_resource(next(clash.size));
                // The game must not see this press.
                held.clear_just_pressed(KeyCode::KeyG);
            }
            KeyCode::Escape => {
                exit.write(AppExit::Success);
            }
            code => {
                let is_slower = matches!(code, KeyCode::Comma) || typed == "-";
                let is_faster = matches!(code, KeyCode::Period) || typed == "+";
                if is_slower {
                    watching.speed = watching.speed.saturating_sub(1);
                } else if is_faster {
                    watching.speed = (watching.speed + 1).min(SPEEDS.len() - 1);
                }
            }
        }
    }
}

/// Takes away the battle and whoever was watching it, and sets up the next one.
fn restart(world: &mut World) {
    let Some(Restart(clash)) = world.remove_resource::<Restart>() else {
        return;
    };
    // Who watched, who played, and the character the game gives to who enters.
    let own: Vec<Entity> = world
        .query::<(Entity, &Player)>()
        .iter(world)
        .filter(|(_, player)| player.id == 0)
        .map(|(entity, _)| entity)
        .collect();
    for entity in own {
        world.despawn(entity);
    }
    battle::clear(world);
    battle::set_up(world, clash);

    let middle = world.resource::<Field>().center;
    let mut watching = world.resource_mut::<Watching>();
    watching.look = middle;
    watching.followed = None;
    watching.seen_engages = 0;
    watching.slow_until = 0.0;
    watching.is_paused = false;
    if watching.plays {
        take_place(world);
    } else {
        world.spawn((
            Player::default(),
            Position(middle),
            Drawn(middle),
            Spectator,
            // The game draws the warnings on the ground and the bars of the
            // casts only for who has a bag, and colors them by side: the
            // Azzurri as friends, the Rossi as danger.
            Faction::Player,
            Team::Blue,
            Inventory::empty(),
            DespawnOnExit(AppState::Playing),
        ));
    }
}

/// The player in place of a tank of the Azzurri, in the middle of their line.
fn take_place(world: &mut World) {
    let army = world.resource::<Army>();
    let tanks: Vec<usize> = (0..army.minds.len())
        .filter(|&it| army.minds[it].side == Team::Blue && army.minds[it].role() == Role::Tank)
        .collect();
    let Some(&chosen) = tanks.get(tanks.len() / 2) else {
        return;
    };
    let mind = army.minds[chosen];
    let Some(at) = world.get::<Position>(mind.entity).map(|at| at.0) else {
        return;
    };
    world.despawn(mind.entity);
    if let ClientId::Client(connection) = mind.client {
        world.despawn(connection);
    }
    let mut person = mind.build.person(0, ClientId::Server, at);
    person.controller = Controller(Some(ClientId::Server));
    let entity = roster::spawn(world, person, mind.side, mind.party);
    let mut army = world.resource_mut::<Army>();
    let mind = &mut army.minds[chosen];
    mind.entity = entity;
    mind.client = ClientId::Server;
    mind.is_played = true;
}

/// The speed of the world: the chosen one, none while paused, slow when an
/// engage starts.
fn pace(
    real: Res<Time<Real>>,
    mut time: ResMut<Time<Virtual>>,
    mut watching: ResMut<Watching>,
    tally: Res<Tally>,
) {
    let now = real.elapsed_secs();
    if tally.engages.len() > watching.seen_engages {
        watching.seen_engages = tally.engages.len();
        let is_rested = now > watching.slow_until + SLOW_REST;
        if watching.slows && !watching.plays && is_rested {
            watching.slow_until = now + SLOW_FOR;
        }
    }
    // Not paused but stopped: the game takes back its own pause.
    let speed = if watching.plays {
        1.0
    } else if watching.is_paused {
        0.0
    } else if now < watching.slow_until {
        watching.speed().min(SLOW)
    } else {
        watching.speed()
    };
    if time.relative_speed() != speed {
        time.set_relative_speed(speed);
    }
}

/// The view made for the size of the battle, the widest before it starts, and
/// moved by the wheel. Who plays has the camera of the game.
fn frame(
    mut commands: Commands,
    scroll: Option<Res<AccumulatedMouseScroll>>,
    clash: Option<Res<Clash>>,
    tally: Res<Tally>,
    mut watching: ResMut<Watching>,
    mut closeness: ResMut<Closeness>,
    window: Single<&Window, With<PrimaryWindow>>,
    zoom: Res<Zoom>,
    mut was_watching: Local<bool>,
) {
    let Some(clash) = clash else {
        return;
    };
    if watching.plays {
        if *was_watching {
            *was_watching = false;
            commands.remove_resource::<Reach>();
            // Back to the usual distance, from where the view had taken it.
            let size = window.physical_size().as_vec2();
            closeness.add(usual_pixels(size) - zoom.pixels);
        }
        return;
    }
    *was_watching = true;
    if let Some(scroll) = scroll {
        watching.wheel -= notches(&scroll).round() as i32;
    }
    let made_for = match clash.size {
        0..=20 => 1,
        21..=50 => 2,
        _ => 3,
    };
    let last = VIEWS.len() as i32 - 1;
    // Both armies whole until the first blow.
    let base = if tally.first_contact.is_none() {
        last
    } else {
        made_for
    };
    watching.wheel = watching.wheel.clamp(-base, last - base);
    let view = base + watching.wheel;
    commands.insert_resource(Reach(VIEWS[view as usize]));
    // As far as the reach allows.
    closeness.add(-1000.0);
}

/// Where the director wants to look: the latest engage, otherwise between the
/// two armies.
fn wanted(
    watching: &mut Watching,
    army: &Army,
    tally: &Tally,
    size: usize,
    clock: f32,
) -> Option<Vec2> {
    let middle = |side| {
        let (sum, count) = army
            .living(side)
            .fold((Vec2::ZERO, 0), |(sum, count), (_, seen)| {
                (sum + seen.at, count + 1)
            });
        (count > 0).then(|| sum / count as f32)
    };
    let between = match (middle(Team::Blue), middle(Team::Red)) {
        (Some(blue), Some(red)) => (blue + red) / 2.0,
        (one, other) => one.or(other)?,
    };
    let is_held = watching
        .followed
        .is_some_and(|(_, since)| clock - since < STAY);
    if !is_held {
        watching.followed = tally
            .engages
            .iter()
            .enumerate()
            .rev()
            .find(|(_, engage)| clock - engage.started < 2.0)
            .map(|(it, _)| (it, clock));
    }
    let engage = watching
        .followed
        .and_then(|(it, _)| tally.engages.get(it))
        .filter(|engage| !engage.is_settled(clock));
    // The larger the battle, the more of the whole front stays in sight.
    let pull = match size {
        0..=20 => 0.85,
        21..=50 => 0.6,
        _ => 0.3,
    };
    Some(engage.map_or(between, |engage| between.lerp(engage.at, pull)))
}

fn direct(
    time: Res<Time<Real>>,
    mut watching: ResMut<Watching>,
    clash: Option<Res<Clash>>,
    army: Res<Army>,
    tally: Res<Tally>,
    field: Res<Field>,
    map: Res<Map>,
    zoom: Res<Zoom>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    motion: Option<Res<AccumulatedMouseMotion>>,
    mut spectator: Query<(&mut Position, &mut Drawn), (With<Spectator>, With<LocalPlayer>)>,
) {
    let (Some(clash), Ok((mut position, mut drawn))) = (clash, spectator.single_mut()) else {
        return;
    };
    let seconds = time.delta_secs().min(0.1);
    // Across the screen along the way between the armies, down it along the lines.
    let mut pan = Vec2::ZERO;
    for (codes, way) in [
        ([KeyCode::KeyA, KeyCode::ArrowLeft], -Field::AXIS),
        ([KeyCode::KeyD, KeyCode::ArrowRight], Field::AXIS),
        ([KeyCode::KeyW, KeyCode::ArrowUp], -Field::LINE),
        ([KeyCode::KeyS, KeyCode::ArrowDown], Field::LINE),
    ] {
        if keys.any_pressed(codes) {
            pan += way * PAN * seconds;
        }
    }
    if mouse.is_some_and(|mouse| mouse.pressed(MouseButton::Middle))
        && let Some(motion) = motion
    {
        // The ground follows the pointer.
        let origin = map.to_screen(watching.look);
        let dragged = motion.delta * zoom.scale;
        let step = |way: Vec2| {
            (map.to_screen(watching.look + way) - origin)
                .length()
                .max(1.0)
        };
        pan -= Field::AXIS * dragged.x / step(Field::AXIS);
        pan -= Field::LINE * dragged.y / step(Field::LINE);
    }
    if pan != Vec2::ZERO {
        watching.is_manual = true;
        watching.look = field.hold(watching.look + pan);
    } else if !watching.is_manual
        && let Some(target) = wanted(&mut watching, &army, &tally, clash.size, clash.clock)
    {
        let away = target - watching.look;
        watching.look += away * (1.0 - (-TURN * seconds).exp());
    }
    position.0 = watching.look;
    drawn.0 = watching.look;
}

/// Who watches sees only the panel of the battle: the windows and bars of the
/// game belong to who plays.
fn hide_interface(
    mut commands: Commands,
    watching: Res<Watching>,
    mut roots: Query<(Entity, &mut Visibility), (With<Node>, Without<ChildOf>, Without<Overlay>)>,
    hidden: Query<(), With<HiddenToWatch>>,
) {
    for (entity, mut visibility) in &mut roots {
        if !watching.plays && *visibility != Visibility::Hidden {
            *visibility = Visibility::Hidden;
            commands.entity(entity).insert(HiddenToWatch);
        } else if watching.plays && hidden.contains(entity) {
            *visibility = Visibility::Inherited;
            commands.entity(entity).remove::<HiddenToWatch>();
        }
    }
}

#[derive(Component)]
struct HiddenToWatch;
