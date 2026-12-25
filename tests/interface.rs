//! The whole game, drawing included, played with mouse and keyboard. Only the
//! window is missing: its events are written by hand.

#[path = "../crates/rules/tests/common/mod.rs"]
mod common;

use std::time::Duration;

use bevy::{
    app::PluginsState,
    audio::AudioPlugin,
    input::{
        ButtonState,
        keyboard::{Key, KeyboardInput},
        mouse::MouseButtonInput,
    },
    log::LogPlugin,
    prelude::*,
    tasks::tick_global_task_pools_on_main_thread,
    time::TimeUpdateStrategy,
    ui::UiGlobalTransform,
    window::{CursorMoved, ExitCondition, PrimaryWindow, WindowEvent, WindowResolution},
    winit::WinitPlugin,
};
use common::{ARENA, Game, START};
use drago::{
    ClientPlugin, RulesPlugin,
    actors::{ActorKind, Facing, Position},
    combat::{cast::Cooldowns, spells::SpellId},
    config::TICKS_PER_SECOND,
    input::Aiming,
    items::{
        catalog::{ItemId, Slot},
        chest::{AtChest, Chest},
        inventory::{Inventory, Place},
    },
    online::ServerAddress,
    settings::{CastMode, Settings},
    state::AppState,
    ui::{
        inventory::{InventoryWindow, ItemSlot},
        settings::SettingsWindow,
    },
    world::{grid::Map, iso::to_screen},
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
    game.steps(5);
    game
}

fn start_playing() -> Game {
    let mut game = start();
    game.click_text("Play");
    game.steps(5);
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
            let text: String = letter.into();
            self.send(KeyboardInput {
                key_code: KeyCode::KeyA,
                logical_key: Key::Character(text.as_str().into()),
                state: ButtonState::Pressed,
                text: Some(text.as_str().into()),
                repeat: false,
                window,
            });
            self.steps(1);
        }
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

    fn press(&mut self, key: KeyCode) {
        self.key(key, ButtonState::Pressed);
        self.key(key, ButtonState::Released);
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
        let (camera, transform) = world
            .query_filtered::<(&Camera, &GlobalTransform), With<Camera2d>>()
            .single(world)
            .unwrap();
        camera
            .world_to_viewport(transform, to_screen(ground).extend(0.0))
            .unwrap()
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
    game.resource_mut::<Settings>().cast_mode = CastMode::Click;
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
    game.resource_mut::<Settings>().cast_mode = CastMode::Press;
    let spot = game.on_screen(START + Vec2::new(0.0, 2.0));
    game.point(spot);
    game.key(KeyCode::KeyQ, ButtonState::Pressed);
    assert_eq!(game.resource::<Aiming>().0, None);
    game.seconds(0.4);
    assert!(!game.get::<Cooldowns>(player).is_ready(SpellId::Slash));
    let facing = game.get::<Facing>(player).0;
    assert!(facing.y > 0.95, "towards the mouse: {facing}");
}

#[test]
fn a_held_button_walks_while_a_spell_is_aimed_and_after_it() {
    let mut game = start_playing();
    let player = game.player();
    let spot = game.on_screen(START + Vec2::new(6.0, 0.0));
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
fn settings_change_with_the_mouse_and_stop_the_game() {
    let mut game = start();
    game.click_text("Impostazioni");
    game.steps(3);
    assert!(game.resource::<SettingsWindow>().is_open);
    game.click_text("Alla pressione");
    game.steps(3);
    assert_eq!(game.resource::<Settings>().cast_mode, CastMode::Press);
    game.press(KeyCode::Escape);
    game.steps(3);
    assert!(!game.resource::<SettingsWindow>().is_open);

    game.click_text("Play");
    game.steps(5);
    let player = game.player();
    let spot = game.on_screen(START + Vec2::new(8.0, 0.0));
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
    game.resource_mut::<Settings>().cast_mode = CastMode::Click;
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

    game.click_text("Indietro");
    game.steps(2);
    assert!(!game.shows("Password"));
    game.click_text("Play");
    game.steps(5);
    assert_eq!(*game.resource::<State<AppState>>().get(), AppState::Playing);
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
