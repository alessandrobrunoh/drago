//! The whole game, drawing included, played with mouse and keyboard. Only the
//! window is missing: its events are written by hand.

#[path = "../../rules/tests/common/mod.rs"]
mod common;

use std::time::Duration;

use bevy::{
    app::PluginsState,
    audio::AudioPlugin,
    input::{
        ButtonState,
        keyboard::{Key, KeyboardInput},
        mouse::{MouseButtonInput, MouseScrollUnit, MouseWheel},
        touch::TouchPhase,
    },
    log::LogPlugin,
    prelude::*,
    tasks::tick_global_task_pools_on_main_thread,
    time::TimeUpdateStrategy,
    ui::UiGlobalTransform,
    window::{CursorMoved, ExitCondition, PrimaryWindow, WindowEvent, WindowResolution},
    winit::WinitPlugin,
};
use bevy_replicon::prelude::FromClient;
use common::{ARENA, Game, START};
use drago_client::{
    ClientPlugin, RulesPlugin,
    actors::{ActorKind, Facing, Player, Position, player::Order},
    battle::{Battle, Lobby, Phase, Queued, Score, Seat, Standing, Standings, Team},
    combat::{cast::Cooldowns, fight::InCombat, mana::Mana, spells::SpellId},
    config::TICKS_PER_SECOND,
    input::Aiming,
    items::{
        catalog::{ItemId, Slot},
        chest::{AtChest, Chest},
        inventory::{Inventory, Place, SpellKey},
    },
    mounts::{Calling, Near, Riding},
    net::Online,
    online::ServerAddress,
    render::Zoom,
    selection::Selection,
    settings::{CastMode, Settings},
    social::{Channel, Companion, Companions, Party, Roster, SocialCommand},
    state::AppState,
    ui::{
        inventory::{InventoryWindow, ItemSlot},
        minimap::Minimap,
        party::PartyWindow,
        settings::SettingsWindow,
    },
    world::grid::{Map, Prop, Slope, tile_center, tile_of},
};

/// The game as `main` starts it, on the menu.
fn start() -> Game {
    let window = Window {
        resolution: WindowResolution::new(1280, 720),
        ..default()
    };
    let mut app = App::new();
    app.add_plugins((
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(window),
                exit_condition: ExitCondition::DontExit,
                ..default()
            })
            .set(AssetPlugin {
                file_path: concat!(env!("CARGO_MANIFEST_DIR"), "/../../apps/client/assets").into(),
                ..default()
            })
            .disable::<WinitPlugin>()
            .disable::<AudioPlugin>()
            .disable::<LogPlugin>(),
        RulesPlugin {
            map: Map::open(START, ARENA),
            luck: 1,
        },
        ClientPlugin,
    ))
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
        1.0 / TICKS_PER_SECOND,
    )));
    while app.plugins_state() == PluginsState::Adding {
        tick_global_task_pools_on_main_thread();
    }
    app.finish();
    app.cleanup();
    let mut game = Game { app };
    wait_for_font(&mut game);
    game.steps(5);
    game
}

/// Texts change size when their font arrives, and buttons move with them.
fn wait_for_font(game: &mut Game) {
    let font: Handle<Font> = game
        .resource::<AssetServer>()
        .load("fonts/Jersey10-Regular.ttf");
    for _ in 0..1000 {
        if game.resource::<AssetServer>().is_loaded(&font) {
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
        game.steps(1);
    }
    panic!("the font is not there");
}

fn start_playing() -> Game {
    let mut game = start();
    game.click_text("Play");
    game.steps(5);
    game
}

/// Everything asked to the server, which is not there.
#[derive(Resource, Default)]
struct Asked(Vec<SocialCommand>);

/// The screen of who plays with others.
fn start_online() -> Game {
    let mut game = start_playing();
    game.app.init_resource::<Asked>().add_systems(
        Update,
        |mut inbox: MessageReader<FromClient<SocialCommand>>, mut asked: ResMut<Asked>| {
            asked.0.extend(inbox.read().map(|it| it.message.clone()));
        },
    );
    game.app.world_mut().insert_resource(Online);
    game.steps(3);
    game
}

/// What a person does with mouse and keyboard.
trait Hands {
    fn window(&mut self) -> Entity;
    fn send(&mut self, event: impl Into<WindowEvent> + Message + Clone);
    fn point(&mut self, at: Vec2);
    fn button(&mut self, button: MouseButton, state: ButtonState);
    fn click(&mut self, at: Vec2, button: MouseButton);
    fn drag(&mut self, from: Vec2, to: Vec2);
    fn wheel(&mut self, notches: i32);
    fn key(&mut self, key: KeyCode, state: ButtonState);
    fn press(&mut self, key: KeyCode);
    fn write(&mut self, text: &str);
    fn shows(&mut self, text: &str) -> bool;
    fn click_text(&mut self, text: &str);
    fn slot(&mut self, place: Place) -> Vec2;
    fn on_screen(&mut self, ground: Vec2) -> Vec2;
}

impl Hands for Game {
    fn window(&mut self) -> Entity {
        let world = self.app.world_mut();
        world
            .query_filtered::<Entity, With<PrimaryWindow>>()
            .single(world)
            .unwrap()
    }

    fn send(&mut self, event: impl Into<WindowEvent> + Message + Clone) {
        self.app.world_mut().write_message(event.clone());
        self.app
            .world_mut()
            .write_message::<WindowEvent>(event.into());
    }

    fn point(&mut self, at: Vec2) {
        let window = self.window();
        self.app
            .world_mut()
            .get_mut::<Window>(window)
            .unwrap()
            .set_cursor_position(Some(at));
        self.send(CursorMoved {
            window,
            position: at,
            delta: None,
        });
        self.steps(2);
    }

    fn button(&mut self, button: MouseButton, state: ButtonState) {
        let window = self.window();
        self.send(MouseButtonInput {
            button,
            state,
            window,
        });
        self.steps(2);
    }

    fn click(&mut self, at: Vec2, button: MouseButton) {
        self.point(at);
        self.button(button, ButtonState::Pressed);
        self.button(button, ButtonState::Released);
    }

    fn drag(&mut self, from: Vec2, to: Vec2) {
        self.point(from);
        self.button(MouseButton::Left, ButtonState::Pressed);
        for part in [0.3, 0.6, 1.0] {
            self.point(from.lerp(to, part));
        }
        self.button(MouseButton::Left, ButtonState::Released);
    }

    /// Up when positive. Then the camera has the time to stop.
    fn wheel(&mut self, notches: i32) {
        let window = self.window();
        for _ in 0..notches.abs() {
            self.send(MouseWheel {
                unit: MouseScrollUnit::Line,
                x: 0.0,
                y: notches.signum() as f32,
                window,
                phase: TouchPhase::Moved,
            });
            self.steps(2);
        }
        self.seconds(0.6);
    }

    fn shows(&mut self, text: &str) -> bool {
        let world = self.app.world_mut();
        world
            .query::<&Text>()
            .iter(world)
            .any(|shown| shown.contains(text))
    }

    fn write(&mut self, text: &str) {
        let window = self.window();
        for letter in text.chars() {
            let key_code = match letter {
                'i' => KeyCode::KeyI,
                'q' => KeyCode::KeyQ,
                'w' => KeyCode::KeyW,
                'e' => KeyCode::KeyE,
                _ => KeyCode::KeyA,
            };
            let text: String = letter.into();
            for state in [ButtonState::Pressed, ButtonState::Released] {
                self.send(KeyboardInput {
                    key_code,
                    logical_key: Key::Character(text.as_str().into()),
                    state,
                    text: state.is_pressed().then(|| text.as_str().into()),
                    repeat: false,
                    window,
                });
                self.steps(1);
            }
        }
    }

    fn press(&mut self, key: KeyCode) {
        self.key(key, ButtonState::Pressed);
        self.key(key, ButtonState::Released);
    }

    fn key(&mut self, key: KeyCode, state: ButtonState) {
        let window = self.window();
        let logical_key = match key {
            KeyCode::Backspace => Key::Backspace,
            KeyCode::Enter => Key::Enter,
            KeyCode::Escape => Key::Escape,
            KeyCode::Tab => Key::Tab,
            _ => Key::Dead(None),
        };
        self.send(KeyboardInput {
            key_code: key,
            logical_key,
            state,
            text: None,
            repeat: false,
            window,
        });
        self.steps(2);
    }

    fn click_text(&mut self, text: &str) {
        let world = self.app.world_mut();
        let middle = world
            .query::<(&Text, &UiGlobalTransform)>()
            .iter(world)
            .find(|(shown, _)| shown.contains(text))
            .unwrap_or_else(|| panic!("\"{text}\" is on the screen"))
            .1
            .translation;
        self.click(middle, MouseButton::Left);
    }

    fn slot(&mut self, place: Place) -> Vec2 {
        let world = self.app.world_mut();
        world
            .query::<(&ItemSlot, &UiGlobalTransform)>()
            .iter(world)
            .find(|(slot, _)| slot.0 == place)
            .expect("the slot is on the screen")
            .1
            .translation
    }

    fn on_screen(&mut self, ground: Vec2) -> Vec2 {
        let world = self.app.world_mut();
        let at = world.resource::<Map>().to_screen(ground);
        let (camera, transform) = world
            .query_filtered::<(&Camera, &GlobalTransform), With<Camera2d>>()
            .single(world)
            .unwrap();
        camera.world_to_viewport(transform, at.extend(0.0)).unwrap()
    }
}

fn item(game: &mut Game, place: Place) -> Option<ItemId> {
    let player = game.player();
    game.get::<Inventory>(player)
        .get(place, game.resource::<Chest>())
        .map(|item| item.id)
}

#[test]
fn play_walk_and_aim_a_spell() {
    let mut game = start();
    assert_eq!(*game.resource::<State<AppState>>().get(), AppState::Menu);
    game.click_text("Play");
    game.steps(5);
    assert_eq!(*game.resource::<State<AppState>>().get(), AppState::Playing);

    let player = game.player();
    let goal = START + Vec2::new(3.0, -1.0);
    let spot = game.on_screen(goal);
    game.click(spot, MouseButton::Right);
    game.seconds(1.5);
    let position = game.get::<Position>(player).0;
    assert!(position.distance(goal) < 0.3, "{position} is not {goal}");

    // The key only shows where the spell will go: the click casts it.
    game.resource_mut::<Settings>().cast_mode = CastMode::Confirm;
    game.press(KeyCode::KeyQ);
    assert_eq!(game.resource::<Aiming>().0, Some(SpellId::Slash));
    assert!(game.get::<Cooldowns>(player).is_ready(SpellId::Slash));
    let spot = game.on_screen(position + Vec2::new(2.0, 0.0));
    game.click(spot, MouseButton::Left);
    game.seconds(0.5);
    assert_eq!(game.resource::<Aiming>().0, None);
    assert!(!game.get::<Cooldowns>(player).is_ready(SpellId::Slash));

    // The right button gives up.
    game.press(KeyCode::KeyW);
    assert!(game.resource::<Aiming>().0.is_some());
    game.click(spot, MouseButton::Right);
    assert_eq!(game.resource::<Aiming>().0, None);
}

#[test]
fn a_tree_is_transparent_only_while_somebody_is_behind_it() {
    let mut game = start();
    let tree = tile_of(START) + IVec2::ONE;
    let mut map = game.resource_mut::<Map>();
    map.tile_mut(tree).unwrap().set_prop(Some(Prop::Oak));
    game.click_text("Play");
    game.seconds(0.5);
    let is_faded = |game: &mut Game| {
        let world = game.app.world_mut();
        let mut sprites = world.query::<&Sprite>();
        sprites
            .iter(world)
            .any(|sprite| sprite.color.alpha() == 0.25)
    };
    assert!(is_faded(&mut game));

    let player = game.player();
    game.place(player, START + Vec2::splat(4.0));
    game.seconds(0.5);
    assert!(!is_faded(&mut game));
}

#[test]
fn a_click_on_high_ground_leads_up_the_stairs() {
    let mut game = start();
    let hill = tile_of(START) - IVec2::new(7, 0);
    let mut map = game.resource_mut::<Map>();
    for y in -2..=2 {
        for x in -2..=2 {
            let tile = map.tile_mut(hill + IVec2::new(x, y)).unwrap();
            tile.set_height(2);
        }
    }
    for y in -1..=1 {
        for (x, low) in [(3, 1), (4, 0)] {
            let tile = map.tile_mut(hill + IVec2::new(x, y)).unwrap();
            tile.set_stairs(Slope::X, low);
        }
    }
    map.round_edges();
    game.click_text("Play");
    game.steps(5);

    let player = game.player();
    let goal = tile_center(hill) + Vec2::new(0.0, 1.5);
    let spot = game.on_screen(goal);
    game.click(spot, MouseButton::Right);
    game.seconds(4.0);
    let position = game.get::<Position>(player).0;
    assert!(position.distance(goal) < 0.3, "{position} is not {goal}");
}

#[test]
fn letting_the_key_go_casts() {
    let mut game = start_playing();
    let player = game.player();
    assert_eq!(game.resource::<Settings>().cast_mode, CastMode::Release);
    let spot = game.on_screen(START + Vec2::new(2.0, 0.0));
    game.point(spot);

    game.key(KeyCode::KeyQ, ButtonState::Pressed);
    game.seconds(0.4);
    assert_eq!(game.resource::<Aiming>().0, Some(SpellId::Slash));
    assert!(game.get::<Cooldowns>(player).is_ready(SpellId::Slash));
    game.key(KeyCode::KeyQ, ButtonState::Released);
    game.seconds(0.4);
    assert_eq!(game.resource::<Aiming>().0, None);
    assert!(!game.get::<Cooldowns>(player).is_ready(SpellId::Slash));

    // The right button gives up before the key goes up.
    game.key(KeyCode::KeyE, ButtonState::Pressed);
    game.key(KeyCode::KeyE, ButtonState::Released);
    game.seconds(0.5);
    let whirlwind = SpellId::Whirlwind;
    assert!(!game.get::<Cooldowns>(player).is_ready(whirlwind));
    game.seconds(1.5);
    game.key(KeyCode::KeyQ, ButtonState::Pressed);
    game.click(spot, MouseButton::Right);
    game.key(KeyCode::KeyQ, ButtonState::Released);
    game.seconds(0.4);
    assert!(game.get::<Cooldowns>(player).is_ready(SpellId::Slash));
    let position = game.get::<Position>(player).0;
    assert!(position.distance(START) < 0.01, "cancelling is not walking");
}

#[test]
fn pressing_the_key_casts_at_once() {
    let mut game = start_playing();
    let player = game.player();
    game.resource_mut::<Settings>().cast_mode = CastMode::Click;
    let spot = game.on_screen(START + Vec2::new(0.0, 2.0));
    game.point(spot);
    game.key(KeyCode::KeyQ, ButtonState::Pressed);
    assert_eq!(game.resource::<Aiming>().0, None);
    game.seconds(0.4);
    assert!(!game.get::<Cooldowns>(player).is_ready(SpellId::Slash));
    let facing = game.get::<Facing>(player).0;
    assert!(facing.y > 0.95, "towards the mouse: {facing}");

    // Without its target a spell says so: it neither starts nor waits for a click.
    game.seconds(1.5);
    game.press(KeyCode::KeyW);
    assert!(game.shows("Nessun bersaglio"));
    assert_eq!(game.resource::<Aiming>().0, None);
    game.seconds(0.4);
    let blow = SpellId::StunningBlow;
    assert!(game.get::<Cooldowns>(player).is_ready(blow));
    game.dummy(ActorKind::Goblin, START + Vec2::new(0.0, 2.0));
    game.steps(3);
    game.press(KeyCode::KeyW);
    game.seconds(0.6);
    assert!(!game.get::<Cooldowns>(player).is_ready(blow));
}

#[test]
fn a_held_button_walks_while_a_spell_is_aimed_and_after_it() {
    let mut game = start_playing();
    let player = game.player();
    // Straight to the right, above the small map.
    let spot = game.on_screen(START + Vec2::new(4.0, -4.0));
    game.point(spot);
    game.button(MouseButton::Right, ButtonState::Pressed);
    game.seconds(0.3);
    let start = game.get::<Position>(player).0;
    game.key(KeyCode::KeyQ, ButtonState::Pressed);
    game.seconds(0.3);
    let aiming = game.get::<Position>(player).0;
    assert!(aiming.distance(start) > 0.9, "the walk went on");
    game.key(KeyCode::KeyQ, ButtonState::Released);
    game.seconds(0.6);
    assert!(!game.get::<Cooldowns>(player).is_ready(SpellId::Slash));
    let after = game.get::<Position>(player).0;
    assert!(after.distance(aiming) > 1.0, "and after the blow");
}

#[test]
fn the_wheel_moves_the_camera_and_clicks_still_land_where_they_should() {
    let mut game = start_playing();
    let player = game.player();
    let interface = game.resource::<UiScale>().0;
    let goal = START + Vec2::new(3.0, -1.0);
    let middle = game.on_screen(START);
    game.point(middle);
    let usual = game.on_screen(goal).distance(middle);

    game.wheel(20);
    let near = game.on_screen(goal).distance(game.on_screen(START));
    assert!((near / usual - 2.0).abs() < 0.02, "{near} and {usual}");
    game.wheel(-20);
    let far = game.on_screen(goal).distance(game.on_screen(START));
    assert!((far / usual - 2.0 / 3.0).abs() < 0.02, "{far} and {usual}");
    assert_eq!(game.resource::<UiScale>().0, interface);

    let spot = game.on_screen(goal);
    game.click(spot, MouseButton::Right);
    game.seconds(1.5);
    let position = game.get::<Position>(player).0;
    assert!(position.distance(goal) < 0.3, "{position} is not {goal}");

    // Over a window, or behind the settings, the wheel is not for the world.
    let zoom = *game.resource::<Zoom>();
    game.press(KeyCode::KeyI);
    let slot = game.slot(Place::Bag(0));
    game.point(slot);
    game.wheel(1);
    assert_eq!(*game.resource::<Zoom>(), zoom);
    game.press(KeyCode::KeyI);
    game.point(middle);
    game.press(KeyCode::Escape);
    assert!(game.resource::<SettingsWindow>().is_open);
    game.wheel(1);
    assert_eq!(*game.resource::<Zoom>(), zoom);
    game.press(KeyCode::Escape);
    game.wheel(1);
    assert_ne!(*game.resource::<Zoom>(), zoom);
}

#[test]
fn a_click_on_an_enemy_attacks_it_until_it_falls() {
    let mut game = start_playing();
    let enemy = game.dummy(ActorKind::Goblin, START + Vec2::new(4.0, 0.0));
    game.steps(3);
    let spot = game.on_screen(START + Vec2::new(4.0, 0.0)) - Vec2::new(0.0, 30.0);
    game.click(spot, MouseButton::Right);
    game.seconds(4.0);
    assert!(game.health(enemy) < 180.0, "{}", game.health(enemy));
}

#[test]
fn a_left_click_selects_without_attacking() {
    let mut game = start_playing();
    let me = game.player();
    let place = START + Vec2::new(4.0, 0.0);
    let enemy = game.dummy(ActorKind::Goblin, place);
    let other = game.guest(7, START + Vec2::new(0.0, 4.0));
    game.steps(3);
    assert!(game.shows("Avventuriero") && game.shows("200 / 200"));

    let body = Vec2::new(0.0, 30.0);
    let spot = game.on_screen(place) - body;
    game.click(spot, MouseButton::Left);
    assert_eq!(game.resource::<Selection>().0, Some(enemy));
    assert!(game.shows("Goblin") && game.shows("250 / 250"));
    game.seconds(1.0);
    assert_eq!(game.get::<Order>(me), Order::None);
    assert_eq!(game.get::<Position>(me).0, START);

    // Another person too, without starting a fight.
    let spot = game.on_screen(START + Vec2::new(0.0, 4.0)) - body;
    game.click(spot, MouseButton::Left);
    assert_eq!(game.resource::<Selection>().0, Some(other));
    assert!(game.shows("Ospite 7"));
    assert_eq!(game.get::<Order>(me), Order::None);

    // Oneself is like the empty ground: nobody is selected any more.
    let spot = game.on_screen(START) - body;
    game.click(spot, MouseButton::Left);
    assert_eq!(game.resource::<Selection>().0, None);

    // The right button selects too, until the enemy falls.
    let spot = game.on_screen(place) - body;
    game.click(spot, MouseButton::Right);
    assert_eq!(game.resource::<Selection>().0, Some(enemy));
    assert_eq!(game.get::<Order>(me), Order::Attack(enemy));
    game.set_health(enemy, 0.0);
    game.steps(5);
    assert_eq!(game.resource::<Selection>().0, None);
}

#[test]
fn without_mana_the_key_says_so() {
    let mut game = start_playing();
    let me = game.player();
    game.set(
        me,
        Mana {
            current: 1.0,
            ..default()
        },
    );
    game.press(KeyCode::KeyE);
    assert!(game.shows("Mana insufficiente"));
    assert_eq!(game.resource::<Aiming>().0, None);
    game.seconds(0.5);
    assert!(game.get::<Cooldowns>(me).is_ready(SpellId::Whirlwind));
}

/// Whether a text is there and nothing hides it.
fn is_seen(game: &mut Game, text: &str) -> bool {
    let world = game.app.world_mut();
    world
        .query::<(&Text, &ComputedNode, &InheritedVisibility)>()
        .iter(world)
        .any(|(shown, node, visibility)| shown.0 == text && node.size().x > 0.0 && visibility.get())
}

#[test]
fn the_key_of_the_animal_gets_on_and_off() {
    let mut game = start_playing();
    let me = game.player();
    assert!(is_seen(&mut game, "A") && !is_seen(&mut game, "Smonta"));
    assert!(!is_seen(&mut game, "Cavallo in arrivo"));

    game.press(KeyCode::KeyA);
    game.steps(3);
    assert!(is_seen(&mut game, "Cavallo in arrivo"));
    game.seconds(3.1);
    assert!(game.has::<Riding>(me));
    assert!(!is_seen(&mut game, "Cavallo in arrivo"));

    // A horse has no spells: only its own key is left.
    assert!(is_seen(&mut game, "A") && is_seen(&mut game, "Smonta"));
    for key in SpellKey::ALL {
        assert!(!is_seen(&mut game, key.label()));
    }
    game.resource_mut::<Settings>().cast_mode = CastMode::Confirm;
    game.press(KeyCode::KeyQ);
    assert_eq!(game.resource::<Aiming>().0, None);

    game.press(KeyCode::KeyA);
    game.steps(3);
    assert!(!game.has::<Riding>(me));
    assert!(game.has::<Near>(me));
    assert!(!is_seen(&mut game, "Smonta"));
    for key in SpellKey::ALL {
        assert!(is_seen(&mut game, key.label()));
    }
}

#[test]
fn the_key_of_the_animal_says_why_it_does_nothing() {
    let mut game = start_playing();
    let me = game.player();
    game.set(me, InCombat::default());
    game.press(KeyCode::KeyA);
    assert!(game.shows("Non puoi salire in combattimento"));
    // The seconds to wait are written on the key.
    assert!(is_seen(&mut game, "10"));
    assert!(!game.has::<Calling>(me));

    game.app.world_mut().entity_mut(me).remove::<InCombat>();
    game.press(KeyCode::KeyI);
    let saddle = game.slot(Place::Equipped(Slot::Mount));
    game.click(saddle, MouseButton::Right);
    game.press(KeyCode::KeyI);
    assert_eq!(item(&mut game, Place::Equipped(Slot::Mount)), None);
    assert!(!is_seen(&mut game, "A"));
    game.press(KeyCode::KeyA);
    assert!(game.shows("Nessuna cavalcatura equipaggiata"));
}

#[test]
fn the_party_window_goes_where_it_is_dragged() {
    let mut game = start_online();
    let me = game.player();
    let world = game.app.world_mut();
    let window = world
        .query_filtered::<Entity, With<PartyWindow>>()
        .single(world)
        .unwrap();
    let is_shown = |game: &Game| game.get::<InheritedVisibility>(window).get();
    assert!(!is_shown(&game), "nobody else is there");

    game.set(me, Party(1));
    let companion = |name: &str, health| Companion {
        name: name.to_owned(),
        health,
        position: START,
    };
    game.resource_mut::<Companions>().0 = vec![companion("Anna", 1.0), companion("Bruno", 0.5)];
    game.steps(3);
    assert!(is_shown(&game));
    for text in ["Gruppo (3/5)", "Anna", "Bruno"] {
        assert!(game.shows(text), "{text} is on the screen");
    }

    let before = area(&game, window);
    let way = Vec2::new(300.0, 200.0);
    let hold = before.min + Vec2::new(20.0, 60.0);
    game.drag(hold, hold + way);
    game.steps(2);
    let after = area(&game, window);
    assert!(after.min.distance(before.min + way) < 2.0, "{after:?}");
    let kept = game.resource::<Settings>().party_window.as_vec2();
    assert!(kept.distance(after.min) < 2.0, "{kept}");

    // It never leaves the screen, not even in part.
    let hold = after.min + Vec2::new(20.0, 60.0);
    game.drag(hold, Vec2::new(1275.0, 715.0));
    game.steps(2);
    let corner = area(&game, window);
    assert!(
        corner.max.cmple(Vec2::new(1280.5, 720.5)).all(),
        "{corner:?}"
    );
    // From there it comes back at once.
    let hold = corner.min + Vec2::new(20.0, 60.0);
    game.drag(hold, hold - way);
    game.steps(2);
    let back = area(&game, window);
    assert!(back.min.distance(corner.min - way) < 2.0, "{back:?}");

    game.click_text("Esci");
    assert_eq!(game.resource::<Asked>().0, [SocialCommand::LeaveParty]);
    game.app.world_mut().entity_mut(me).remove::<Party>();
    game.steps(3);
    assert!(!is_shown(&game));
}

#[test]
fn settings_change_with_the_mouse_and_stop_the_game() {
    let mut game = start();
    game.click_text("Impostazioni");
    game.steps(3);
    assert!(game.resource::<SettingsWindow>().is_open);
    game.click_text("Con conferma");
    game.steps(3);
    assert_eq!(game.resource::<Settings>().cast_mode, CastMode::Confirm);
    game.press(KeyCode::Escape);
    game.steps(3);
    assert!(!game.resource::<SettingsWindow>().is_open);
    // The same key opens them on the starting screen too.
    game.press(KeyCode::Escape);
    assert!(game.resource::<SettingsWindow>().is_open);
    game.press(KeyCode::Escape);
    assert!(!game.resource::<SettingsWindow>().is_open);

    game.click_text("Play");
    game.steps(5);
    let player = game.player();
    let spot = game.on_screen(START + Vec2::new(4.0, -4.0));
    game.click(spot, MouseButton::Right);
    game.seconds(0.3);
    game.press(KeyCode::Escape);
    assert!(game.resource::<SettingsWindow>().is_open);
    let stopped = game.get::<Position>(player).0;
    game.seconds(0.5);
    assert_eq!(game.get::<Position>(player).0, stopped);
    // Keys are for the window now.
    game.press(KeyCode::KeyQ);
    game.press(KeyCode::Escape);
    game.seconds(0.5);
    assert!(game.get::<Cooldowns>(player).is_ready(SpellId::Slash));
    assert!(game.get::<Position>(player).0.distance(stopped) > 1.0);
}

#[test]
fn aim_at_another_player() {
    let mut game = start_playing();
    game.resource_mut::<Settings>().cast_mode = CastMode::Confirm;
    let me = game.player();
    let other = game.guest(7, START + Vec2::X * 2.0);
    game.steps(5);
    let spot = game.on_screen(START + Vec2::X * 2.0);
    let full = game.health(other);
    game.press(KeyCode::KeyW);
    assert_eq!(game.resource::<Aiming>().0, Some(SpellId::StunningBlow));
    game.click(spot, MouseButton::Left);
    game.seconds(1.0);
    let wounded = game.health(other);
    assert!(wounded < full);

    // Healing while pointing at somebody else is still for oneself.
    game.wield(me, 1);
    game.set_health(me, 500.0);
    game.press(KeyCode::KeyW);
    assert_eq!(game.resource::<Aiming>().0, Some(SpellId::Heal));
    game.click(spot, MouseButton::Left);
    game.seconds(1.0);
    assert!(game.health(me) > 500.0);
    assert_eq!(game.health(other), wounded);
}

#[test]
fn write_name_and_password() {
    let mut game = start();
    // Nobody answers on this port.
    game.app
        .world_mut()
        .insert_resource(ServerAddress("http://127.0.0.1:9".to_owned()));
    game.click_text("Online");
    game.write("Annna");
    game.press(KeyCode::Backspace);
    game.press(KeyCode::Backspace);
    game.write("a");
    game.press(KeyCode::Tab);
    game.write("segreta");
    assert!(game.shows("Anna") && game.shows("*******_"));
    assert!(!game.shows("Annn") && !game.shows("segreta"));

    // The key that would start the game now belongs to the form.
    game.press(KeyCode::Enter);
    for _ in 0..200 {
        if game.shows("Il server non risponde") {
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
        game.steps(1);
    }
    assert!(game.shows("Il server non risponde"));
    assert_eq!(*game.resource::<State<AppState>>().get(), AppState::Menu);

    // Esc closes the form, and only then opens the settings.
    game.press(KeyCode::Escape);
    assert!(!game.shows("Password"));
    assert!(!game.resource::<SettingsWindow>().is_open);
    game.press(KeyCode::Escape);
    assert!(game.resource::<SettingsWindow>().is_open);
    game.press(KeyCode::Escape);

    game.click_text("Online");
    game.steps(2);
    game.click_text("Indietro");
    game.steps(2);
    assert!(!game.shows("Password"));
    game.click_text("Play");
    game.steps(5);
    assert_eq!(*game.resource::<State<AppState>>().get(), AppState::Playing);
}

#[test]
fn who_writes_does_not_play() {
    let mut game = start_online();
    game.resource_mut::<Settings>().cast_mode = CastMode::Confirm;
    game.press(KeyCode::Enter);
    assert!(game.shows("Globale: _"));
    game.write("qwei");
    assert!(game.shows("Globale: qwei_"));
    assert_eq!(game.resource::<Aiming>().0, None);
    assert!(!game.resource::<InventoryWindow>().is_open);
    let me = game.player();
    game.write("a");
    game.press(KeyCode::Backspace);
    assert!(!game.has::<Calling>(me));

    // TAB chooses who reads, and does not show the people.
    game.key(KeyCode::Tab, ButtonState::Pressed);
    assert!(game.shows("Gruppo: qwei_") && !game.shows("stanno giocando"));
    game.key(KeyCode::Tab, ButtonState::Released);
    game.press(KeyCode::Tab);
    game.press(KeyCode::Enter);
    let said = SocialCommand::Say {
        channel: Channel::World,
        text: "qwei".to_owned(),
    };
    assert_eq!(game.resource::<Asked>().0, [said]);
    assert!(!game.shows("Globale:"));

    // Esc closes one thing at a time.
    game.press(KeyCode::KeyI);
    game.press(KeyCode::Enter);
    game.write("no");
    game.press(KeyCode::Escape);
    assert!(!game.shows("Globale:"));
    assert!(game.resource::<InventoryWindow>().is_open);
    game.press(KeyCode::Escape);
    assert!(!game.resource::<InventoryWindow>().is_open);
    assert_eq!(game.resource::<Asked>().0.len(), 1);

    // The settings do not open over the chat, nor the chat over them.
    game.press(KeyCode::Enter);
    game.press(KeyCode::Escape);
    assert!(!game.shows("Globale:"));
    assert!(!game.resource::<SettingsWindow>().is_open);
    game.press(KeyCode::Escape);
    assert!(game.resource::<SettingsWindow>().is_open);
    game.press(KeyCode::Enter);
    assert!(!game.shows("Globale:"));
    game.press(KeyCode::Escape);
    assert!(!game.resource::<SettingsWindow>().is_open);

    // The keys work again.
    game.press(KeyCode::KeyQ);
    assert_eq!(game.resource::<Aiming>().0, Some(SpellId::Slash));
}

#[test]
fn there_is_no_chat_alone() {
    let mut game = start_playing();
    game.press(KeyCode::Enter);
    assert!(!game.shows("Globale:"));
    game.key(KeyCode::Tab, ButtonState::Pressed);
    assert!(!game.shows("giocando"));
}

#[test]
fn tab_shows_people_and_results() {
    let mut game = start_online();
    let me = game.player();
    let own_name = game.get::<Player>(me).name;
    let names = ["Anna".to_owned(), own_name.clone()];
    game.resource_mut::<Roster>().0 = names.to_vec();
    game.steps(2);
    assert!(!game.shows("2 persone stanno giocando"));
    game.key(KeyCode::Tab, ButtonState::Pressed);
    assert!(game.shows("2 persone stanno giocando"));
    game.steps(2);
    game.click_text("Invita");
    let invited = SocialCommand::Invite {
        name: "Anna".to_owned(),
    };
    assert_eq!(game.resource::<Asked>().0, [invited]);

    // More people than the table can hold.
    game.resource_mut::<Roster>().0 = (0..45).map(|index| format!("Persona {index}")).collect();
    game.steps(2);
    assert!(game.shows("Persona 39") && !game.shows("Persona 40"));
    assert!(game.shows("e altri 5"));
    game.key(KeyCode::Tab, ButtonState::Released);
    assert!(!game.shows("stanno giocando"));

    // In a battle the table is another one.
    game.set(me, Team::Blue);
    game.resource_mut::<Battle>().phase = Phase::Fighting;
    let line = |name: &str, team, kills| Standing {
        name: name.to_owned(),
        team,
        score: Score {
            kills,
            damage: 1234.4,
            ..default()
        },
    };
    game.resource_mut::<Standings>().0 = vec![
        line(&own_name, Team::Blue, 3),
        line("Avversario", Team::Red, 0),
    ];
    game.steps(2);
    assert!(!game.shows("Uccisioni"));
    game.key(KeyCode::Tab, ButtonState::Pressed);
    for text in ["Uccisioni", "Azzurri", "Rossi", "Avversario", "1234"] {
        assert!(game.shows(text), "{text} is on the screen");
    }
    game.key(KeyCode::Tab, ButtonState::Released);
    assert!(!game.shows("Uccisioni"));

    // At the end it opens by itself.
    game.resource_mut::<Battle>().phase = Phase::Over(Some(Team::Blue));
    game.steps(2);
    assert!(game.shows("Uccisioni"));
}

#[test]
fn the_room_covers_the_game_until_the_battle() {
    let mut game = start_online();
    let me = game.player();
    let own_name = game.get::<Player>(me).name;
    let seat = |name: &str, team, is_ready| Seat {
        name: name.to_owned(),
        team,
        is_ready,
    };
    let own = Queued {
        ticket: 1,
        team: Team::Blue,
        is_ready: false,
    };
    game.resource_mut::<Lobby>().0 = vec![
        seat(&own_name, Team::Blue, false),
        seat("Avversario", Team::Red, true),
    ];
    assert!(!game.shows("Esci dalla coda"));
    game.set(me, own);
    game.steps(3);
    for text in ["Azzurri 1/10", "Rossi 1/10", "Avversario", "Pronti 1 su 2"] {
        assert!(game.shows(text), "{text} is on the screen");
    }

    // Neither the keys nor the mouse reach the world.
    game.press(KeyCode::KeyQ);
    assert_eq!(game.resource::<Aiming>().0, None);
    game.press(KeyCode::Enter);
    assert!(!game.shows("Globale:"));

    game.click_text("Entra qui");
    game.click_text("Sono pronto");
    game.set(
        me,
        Queued {
            is_ready: true,
            ..own
        },
    );
    game.steps(2);
    game.click_text("Non sono pronto");
    game.click_text("Esci dalla coda");
    let expected = [
        SocialCommand::ChooseTeam(Team::Red),
        SocialCommand::GetReady { is_ready: true },
        SocialCommand::GetReady { is_ready: false },
        SocialCommand::LeaveBattle,
    ];
    assert_eq!(game.resource::<Asked>().0, expected);

    game.resource_mut::<Battle>().phase = Phase::Starting;
    game.resource_mut::<Battle>().clock = 7.4;
    game.steps(2);
    assert!(game.shows("si parte tra 8"));
    game.app.world_mut().entity_mut(me).remove::<Queued>();
    game.steps(2);
    assert!(!game.shows("Esci dalla coda"));
}

/// Where something of the interface is.
fn area(game: &Game, entity: Entity) -> Rect {
    let node = game.get::<ComputedNode>(entity);
    let middle = game.get::<UiGlobalTransform>(entity).translation;
    Rect::from_center_size(middle, node.size())
}

#[test]
fn inventory_and_map_fit_together() {
    let mut game = start_playing();
    game.press(KeyCode::KeyI);
    let slot = game.slot(Place::Equipped(Slot::Helmet));
    game.click(slot, MouseButton::Left);
    game.steps(3);
    let world = game.app.world_mut();
    let map = world
        .query_filtered::<Entity, With<Minimap>>()
        .single(world)
        .unwrap();
    let slots: Vec<Entity> = world
        .query_filtered::<Entity, With<ItemSlot>>()
        .iter(world)
        .collect();
    let screen = Rect::new(0.0, 0.0, 1280.0, 720.0);
    let map = area(&game, map);
    assert!(screen.contains(map.min) && screen.contains(map.max));
    assert!(!slots.is_empty());
    for slot in slots {
        // The windows are the ancestors that have a color.
        let mut window = area(&game, slot);
        let mut entity = slot;
        while game.has::<ChildOf>(entity) {
            entity = game.get::<ChildOf>(entity).parent();
            if game.has::<BackgroundColor>(entity) {
                window = window.union(area(&game, entity));
            }
        }
        assert!(
            window.intersect(map).is_empty(),
            "{window:?} covers {map:?}"
        );
        assert!(screen.contains(window.min) && screen.contains(window.max));
    }
}

#[test]
fn equip_by_dragging_and_choose_a_spell() {
    let mut game = start_playing();
    game.press(KeyCode::KeyI);
    assert!(game.resource::<InventoryWindow>().is_open);

    let (bag, hand) = (Place::Bag(0), Place::Equipped(Slot::Weapon));
    let (from, to) = (game.slot(bag), game.slot(hand));
    game.drag(from, to);
    assert_eq!(item(&mut game, hand), Some(ItemId::Bow));
    assert_eq!(item(&mut game, bag), Some(ItemId::Sword));

    // A bow is not a helmet: it stays where it was.
    let head = Place::Equipped(Slot::Helmet);
    let (from, to) = (game.slot(hand), game.slot(head));
    game.drag(from, to);
    assert_eq!(item(&mut game, hand), Some(ItemId::Bow));
    assert_eq!(item(&mut game, head), Some(ItemId::LeatherHelmet));

    // The right button is the short way.
    let from = game.slot(bag);
    game.click(from, MouseButton::Right);
    assert_eq!(item(&mut game, hand), Some(ItemId::Sword));

    let helmet = game.slot(head);
    game.click(helmet, MouseButton::Left);
    game.steps(3);
    game.click_text("Grido di guerra");
    let player = game.player();
    let inventory = game.get::<Inventory>(player);
    let chosen = inventory.get(head, &Chest::default()).unwrap().choice();
    assert_eq!(chosen, 1);

    // Clicks on the windows never reach the world behind them.
    assert!(game.get::<Position>(player).0.distance(START) < 0.01);

    game.press(KeyCode::Escape);
    assert!(!game.resource::<InventoryWindow>().is_open);
}

#[test]
fn take_the_spear_from_the_chest() {
    let mut game = start_playing();
    let (player, dragon) = (game.player(), game.dragon());
    game.place(player, ARENA.chest + Vec2::new(-3.0, 0.0));
    game.steps(5);
    let chest = game.on_screen(ARENA.chest) - Vec2::new(0.0, 14.0);

    game.click(chest, MouseButton::Left);
    game.seconds(1.0);
    assert!(!game.has::<AtChest>(player), "still locked");

    game.set_health(dragon, 0.0);
    game.seconds(2.0);
    let chest = game.on_screen(ARENA.chest) - Vec2::new(0.0, 14.0);
    game.click(chest, MouseButton::Left);
    game.seconds(1.5);
    assert!(game.has::<AtChest>(player));

    let (from, to) = (game.slot(Place::Chest(0)), game.slot(Place::Bag(4)));
    game.drag(from, to);
    assert_eq!(item(&mut game, Place::Bag(4)), Some(ItemId::DragonSpear));
    assert_eq!(item(&mut game, Place::Chest(0)), None);

    let (from, to) = (
        game.slot(Place::Bag(4)),
        game.slot(Place::Equipped(Slot::Weapon)),
    );
    game.drag(from, to);
    game.press(KeyCode::Escape);
    game.key(KeyCode::KeyE, ButtonState::Pressed);
    assert_eq!(game.resource::<Aiming>().0, Some(SpellId::FireBreath));
}
