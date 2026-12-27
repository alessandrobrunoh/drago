//! The whole game, drawing included, played with mouse and keyboard. Only the
//! window is missing: its events are written by hand.

#[path = "interface/comfort.rs"]
mod comfort;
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
    actors::{ActorKind, Facing, Player, Position, player::Order, threat::Prey},
    battle::{Battle, Lobby, Phase, Queued, Score, Seat, Standing, Standings, Team},
    combat::{
        attack::AutoAttack, cast::Cooldowns, fight::InCombat, mana::Mana, spells::SpellId,
        status::Statuses,
    },
    config::{MOUNT_RANGE, SCALES, START_GOLD, TICKS_PER_SECOND},
    fame::Fame,
    gold::{Gold, Ledger},
    input::Aiming,
    items::{
        catalog::{ItemId, MarketId, NpcId, Slot},
        chest::{AtChest, Chest},
        crafting::AtCrafter,
        inventory::{Inventory, Item, Place, SpellKey},
        sack::{AtSack, Fallen},
    },
    market::{
        fees::Rate,
        now,
        trade::{Customer, Exchange, Goods},
    },
    mounts::{Calling, Near, Riding},
    net::Online,
    online::ServerAddress,
    render::{Zoom, frames::MOUNT_SIGN},
    selection::Selection,
    settings::{CastMode, Settings},
    social::{Channel, Companion, Companions, Party, Roster, SocialCommand},
    state::AppState,
    ui::{
        crafting::CraftingWindow,
        gold_text,
        inventory::{InventoryWindow, ItemSlot, SackSlot},
        item_card::SpellButton,
        market::BagSlot,
        minimap::Minimap,
        party::PartyWindow,
        settings::SettingsWindow,
        world_map::WorldMap,
    },
    world::grid::{Map, Prop, Slope, Zone, tile_center, tile_of},
};
use drago_rules::gathering::{Deposit, Gathering};

/// The game as `main` starts it, on the menu.
fn start() -> Game {
    start_on(Map::open(START, ARENA), UVec2::new(1280, 720))
}

fn start_on(map: Map, size: UVec2) -> Game {
    let window = Window {
        resolution: WindowResolution::new(size.x, size.y),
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
        RulesPlugin { map, luck: 1 },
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
    let fonts = [10, 15, 20].map(|size| {
        game.resource::<AssetServer>()
            .load::<Font>(format!("fonts/Jersey{size}-Regular.ttf"))
    });
    for _ in 0..1000 {
        if fonts
            .iter()
            .all(|font| game.resource::<AssetServer>().is_loaded(font))
        {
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

/// The same with the city around the start, in a window of any size.
fn start_in_city(size: UVec2) -> Game {
    let mut game = start_on(Map::open_with_city(START, ARENA), size);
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
                'n' => KeyCode::KeyN,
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
            KeyCode::ArrowUp => Key::ArrowUp,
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

fn choose_slash(game: &mut Game, player: Entity) {
    game.inventory(player)
        .choose_spell(Place::Equipped(Slot::Weapon), SpellId::Slash);
    game.steps(2);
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
    choose_slash(&mut game, player);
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
    choose_slash(&mut game, player);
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
    assert!(
        !game
            .get::<Cooldowns>(player)
            .is_ready(SpellId::FuriousBlade)
    );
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
    game.key(KeyCode::KeyW, ButtonState::Pressed);
    assert_eq!(game.resource::<Aiming>().0, None);
    game.seconds(0.6);
    assert!(!game.get::<Cooldowns>(player).is_ready(SpellId::Cleave));
    let facing = game.get::<Facing>(player).0;
    assert!(facing.y > 0.95, "towards the mouse: {facing}");

    // Without its target a spell says so: it neither starts nor waits for a click.
    game.seconds(1.5);
    game.press(KeyCode::KeyQ);
    assert!(game.shows("Nessun bersaglio"));
    assert_eq!(game.resource::<Aiming>().0, None);
    game.seconds(0.4);
    let blow = SpellId::Thrust;
    assert!(game.get::<Cooldowns>(player).is_ready(blow));
    game.dummy(ActorKind::Goblin, START + Vec2::new(0.0, 2.0));
    game.steps(3);
    game.press(KeyCode::KeyQ);
    game.seconds(0.6);
    assert!(!game.get::<Cooldowns>(player).is_ready(blow));
}

#[test]
fn a_held_button_walks_while_a_spell_is_aimed_and_after_it() {
    let mut game = start_playing();
    let player = game.player();
    choose_slash(&mut game, player);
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
    // At least two blows of the sword, after the walk.
    let lost = game.full_health(enemy) - game.health(enemy);
    assert!(lost > 50.0, "{lost}");
}

#[test]
fn a_mark_is_only_over_the_enemies_that_attack_the_player() {
    let mut game = start_playing();
    let me = game.player();
    let other = game.guest(7, START + Vec2::new(0.0, 4.0));
    let mut chasing = |x: f32, target: Entity| {
        let enemy = game.dummy(ActorKind::Goblin, START + Vec2::new(x, 0.0));
        let mut attack = AutoAttack::default();
        attack.target = Some(target);
        game.set(enemy, attack);
        game.set(enemy, Prey::default());
        enemy
    };
    let (mine, not_mine) = (chasing(6.0, me), chasing(8.0, other));
    let is_marked = |game: &mut Game, enemy: Entity| {
        let world = game.app.world_mut();
        world
            .query::<(&Text2d, &ChildOf)>()
            .iter(world)
            .any(|(text, owner)| text.0 == "!" && owner.parent() == enemy)
    };
    game.steps(3);
    assert!(is_marked(&mut game, mine));
    assert!(!is_marked(&mut game, not_mine));

    // It changes its mind.
    game.app
        .world_mut()
        .get_mut::<AutoAttack>(not_mine)
        .unwrap()
        .target = Some(me);
    game.steps(3);
    assert!(is_marked(&mut game, not_mine));

    game.set_health(mine, 0.0);
    game.steps(3);
    assert!(!is_marked(&mut game, mine));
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
    let health = game.full_health(enemy);
    assert!(game.shows("Goblin") && game.shows(&format!("{health} / {health}")));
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
    let mut mana = game.get::<Mana>(me);
    mana.current = 1.0;
    game.set(me, mana);
    game.press(KeyCode::KeyE);
    assert!(game.shows("Mana insufficiente"));
    assert_eq!(game.resource::<Aiming>().0, None);
    game.seconds(0.5);
    assert!(game.get::<Cooldowns>(me).is_ready(SpellId::FuriousBlade));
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
fn a_left_click_gets_on_the_animal_left_nearby() {
    /// Which of its pictures the sign over the animal shows.
    fn sign(game: &mut Game) -> Option<usize> {
        let world = game.app.world_mut();
        let shown: Vec<_> = world
            .query::<&Sprite>()
            .iter(world)
            .filter_map(|sprite| sprite.rect)
            .collect();
        MOUNT_SIGN[0]
            .iter()
            .position(|frame| shown.contains(&frame.rect()))
    }

    let mut game = start_playing();
    let me = game.player();
    let get_off_here = |game: &mut Game| {
        game.press(KeyCode::KeyA);
        game.steps(3);
        assert!(!game.has::<Riding>(me));
    };
    game.press(KeyCode::KeyA);
    game.seconds(3.2);
    assert_eq!(sign(&mut game), None);
    get_off_here(&mut game);
    let spot = game.get::<Near>(me).0;
    game.place(me, spot + Vec2::new(2.0, -2.0));
    game.seconds(0.6);
    assert_eq!(sign(&mut game), Some(0));

    let animal = game.on_screen(spot) - Vec2::Y * 30.0;
    game.point(animal);
    assert_eq!(sign(&mut game), Some(1));
    // The other button walks, as everywhere.
    game.click(animal, MouseButton::Right);
    assert!(!game.has::<Calling>(me));
    game.press(KeyCode::KeyS);

    game.set(me, InCombat::default());
    game.click(animal, MouseButton::Left);
    assert!(game.shows("Non puoi salire in combattimento"));
    assert_eq!(sign(&mut game), Some(2));
    game.app.world_mut().entity_mut(me).remove::<InCombat>();

    // The second click does not change idea.
    let animal = game.on_screen(spot) - Vec2::Y * 30.0;
    game.click(animal, MouseButton::Left);
    game.click(animal, MouseButton::Left);
    assert!(game.has::<Calling>(me));
    assert_eq!(sign(&mut game), None);
    game.seconds(1.1);
    assert!(game.has::<Riding>(me));

    // Out of the circle there is nothing to click.
    get_off_here(&mut game);
    let spot = game.get::<Near>(me).0;
    game.place(me, spot + Vec2::X * (MOUNT_RANGE + 1.0));
    game.seconds(0.6);
    assert_eq!(sign(&mut game), None);
    let animal = game.on_screen(spot) - Vec2::Y * 30.0;
    game.click(animal, MouseButton::Left);
    assert!(!game.has::<Calling>(me));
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
    assert!(game.get::<Cooldowns>(player).is_ready(SpellId::Thrust));
    assert!(game.get::<Position>(player).0.distance(stopped) > 1.0);
}

fn is_on_the_map(game: &Game) -> bool {
    game.resource::<WorldMap>().is_open
}

#[test]
fn the_large_map_is_looked_at_with_the_mouse() {
    let mut game = start_playing();
    let camera = *game.resource::<Zoom>();
    game.press(KeyCode::KeyN);
    game.steps(3);
    assert!(is_on_the_map(&game));
    assert!(game.shows("Vharok, il Drago di Cenere"));
    let whole = game.resource::<WorldMap>().view;
    assert_eq!(whole.zoom, 1.0);

    game.point(Vec2::new(900.0, 300.0));
    game.wheel(5);
    let near = game.resource::<WorldMap>().view;
    assert!(near.zoom > 2.5, "{near:?}");
    // Towards the mouse, up and to the right.
    assert!(near.middle.x > 0.5 && near.middle.y < 0.5, "{near:?}");

    game.drag(Vec2::new(600.0, 360.0), Vec2::new(700.0, 340.0));
    let moved = game.resource::<WorldMap>().view;
    assert_eq!(moved.zoom, near.zoom);
    assert!(moved.middle.x < near.middle.x && moved.middle.y > near.middle.y);

    game.click_text("Su di me");
    game.steps(3);
    let on_me = game.resource::<WorldMap>().view;
    assert!(on_me.zoom >= 4.0 && on_me.middle != moved.middle);

    game.wheel(-20);
    assert_eq!(game.resource::<WorldMap>().view, whole);
    assert_eq!(*game.resource::<Zoom>(), camera);
    game.click_text("X");
    game.steps(3);
    assert!(!is_on_the_map(&game) && !game.shows("Su di me"));
}

#[test]
fn behind_the_large_map_one_only_walks() {
    let mut game = start_playing();
    let player = game.player();
    game.dummy(ActorKind::Goblin, START + Vec2::new(3.0, -3.0));
    let goal = game.on_screen(START + Vec2::new(4.0, 4.0));
    game.click(goal, MouseButton::Right);
    // The key goes up when the map already covers the world.
    game.key(KeyCode::KeyQ, ButtonState::Pressed);
    assert_eq!(game.resource::<Aiming>().0, Some(SpellId::Thrust));
    game.press(KeyCode::KeyN);
    game.key(KeyCode::KeyQ, ButtonState::Released);
    assert_eq!(game.resource::<Aiming>().0, None);
    let before = game.get::<Position>(player).0;
    game.seconds(0.3);
    assert!(game.get::<Position>(player).0.distance(before) > 0.5);

    game.press(KeyCode::KeyQ);
    game.press(KeyCode::Space);
    assert_eq!(game.get::<Order>(player), Order::None);
    game.press(KeyCode::KeyS);
    let stopped = game.get::<Position>(player).0;
    assert!(stopped.distance(START + 4.0) > 0.5, "still on its way");
    for button in [MouseButton::Left, MouseButton::Right] {
        game.click(Vec2::new(700.0, 300.0), button);
        // Outside the frame too.
        game.click(Vec2::new(5.0, 5.0), button);
    }
    game.seconds(0.2);
    assert_eq!(game.get::<Order>(player), Order::None);
    assert_eq!(game.get::<Position>(player).0, stopped);
    assert!(game.get::<Cooldowns>(player).is_ready(SpellId::Thrust));

    game.press(KeyCode::KeyN);
    game.press(KeyCode::Space);
    assert!(matches!(game.get::<Order>(player), Order::Attack(_)));
}

#[test]
fn the_large_map_leaves_its_place_and_opens_only_in_the_game() {
    let mut game = start_online();
    game.press(KeyCode::KeyN);
    assert!(is_on_the_map(&game));
    // Esc closes one thing at a time.
    game.press(KeyCode::Escape);
    assert!(!is_on_the_map(&game) && !game.resource::<SettingsWindow>().is_open);
    game.press(KeyCode::Escape);
    assert!(game.resource::<SettingsWindow>().is_open);
    game.press(KeyCode::KeyN);
    assert!(!is_on_the_map(&game));
    game.press(KeyCode::Escape);

    game.press(KeyCode::Enter);
    game.write("n");
    assert!(game.shows("Globale: n_") && !is_on_the_map(&game));
    game.press(KeyCode::Escape);

    // The bag takes its place, but it can be opened over the bag.
    game.press(KeyCode::KeyN);
    game.press(KeyCode::KeyI);
    game.steps(2);
    assert!(!is_on_the_map(&game) && game.resource::<InventoryWindow>().is_open);
    game.press(KeyCode::KeyN);
    game.steps(2);
    assert!(is_on_the_map(&game));
    game.press(KeyCode::Escape);
    assert!(!is_on_the_map(&game) && game.resource::<InventoryWindow>().is_open);
    game.press(KeyCode::Escape);

    game.press(KeyCode::KeyN);
    let me = game.player();
    game.set(
        me,
        Queued {
            ticket: 1,
            team: Team::Blue,
            is_ready: false,
        },
    );
    game.steps(3);
    assert!(!is_on_the_map(&game));
    game.press(KeyCode::KeyN);
    assert!(!is_on_the_map(&game));
}

/// These texts are whole on the screen.
fn check_whole(game: &mut Game, texts: &[&str], size: UVec2) {
    let screen = Rect::from_corners(Vec2::ZERO, size.as_vec2());
    for text in texts {
        let entity = text_entity(game, text);
        let place = area(game, entity);
        assert!(
            screen.contains(place.min) && screen.contains(place.max),
            "{text} at {place:?} is not in {screen:?}"
        );
    }
}

#[test]
fn the_large_map_fits_in_every_window() {
    for (x, y) in [(1280, 720), (640, 360), (1440, 900), (3440, 1440)] {
        let size = UVec2::new(x, y);
        let mut game = start_in_city(size);
        game.press(KeyCode::KeyN);
        game.steps(3);
        let help = "Rotella: ingrandisce     Trascina: sposta     Clic destro: segnaposto     \
                    N o Esc: chiude";
        check_whole(&mut game, &["Mappa", "X", help, "Città"], size);
    }
}

#[test]
fn the_way_back_to_the_menu_asks_first() {
    let mut game = start();
    let state = |game: &Game| *game.resource::<State<AppState>>().get();
    game.press(KeyCode::Escape);
    assert!(game.shows("Lancio delle spell") && !game.shows("Torna al menu"));
    game.press(KeyCode::Escape);
    game.click_text("Play");
    game.steps(5);

    game.press(KeyCode::Escape);
    game.click_text("Torna al menu");
    game.steps(3);
    assert!(game.shows("ricomincerai da capo"));
    game.click_text("Resta");
    game.steps(3);
    assert!(!game.shows("ricomincerai da capo"));
    // Closing the window is a no.
    game.click_text("Torna al menu");
    game.press(KeyCode::Escape);
    game.press(KeyCode::Escape);
    game.steps(3);
    assert!(game.shows("Torna al menu") && !game.shows("ricomincerai da capo"));
    assert_eq!(state(&game), AppState::Playing);

    game.press(KeyCode::KeyI);
    game.click_text("Torna al menu");
    game.steps(3);
    game.click_text("Sì, esci");
    game.steps(3);
    assert_eq!(state(&game), AppState::Menu);
    assert!(!game.resource::<SettingsWindow>().is_open);
    assert!(!game.shows("Password"));
    let world = game.app.world_mut();
    assert_eq!(world.query::<&Position>().iter(world).count(), 0);

    // Another game starts clean, and goes on.
    game.click_text("Play");
    game.steps(5);
    assert!(!game.resource::<InventoryWindow>().is_open);
    game.dragon();
    let player = game.player();
    let spot = game.on_screen(START + Vec2::new(4.0, -4.0));
    game.click(spot, MouseButton::Right);
    game.seconds(0.5);
    assert!(game.get::<Position>(player).0.distance(START) > 0.5);
}

#[test]
fn leaving_the_others_says_what_happens_and_fits() {
    for (x, y) in [(1280, 720), (1440, 900)] {
        let size = UVec2::new(x, y);
        let mut game = start_on(Map::open(START, ARENA), size);
        game.click_text("Play");
        game.steps(5);
        game.app.world_mut().insert_resource(Online);
        game.press(KeyCode::Escape);
        game.click_text("Torna al menu");
        game.steps(3);
        let saved = "Il personaggio è salvato. In combattimento resta nel mondo per un po'.";
        check_whole(
            &mut game,
            &["Impostazioni", saved, "Sì, esci", "Resta"],
            size,
        );
        game.press(KeyCode::Escape);

        let me = game.player();
        game.set(me, Team::Blue);
        game.press(KeyCode::Escape);
        game.click_text("Torna al menu");
        game.steps(3);
        assert!(game.shows("Se non torni in tempo lasci la battaglia"));
    }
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
    game.press(KeyCode::KeyQ);
    assert_eq!(game.resource::<Aiming>().0, Some(SpellId::Thrust));
    game.click(spot, MouseButton::Left);
    game.seconds(1.0);
    let wounded = game.health(other);
    assert!(wounded < full);

    // Healing while pointing at somebody else is still for oneself.
    game.wield(me, 1);
    game.set_health(me, 500.0);
    game.press(KeyCode::KeyQ);
    assert_eq!(game.resource::<Aiming>().0, Some(SpellId::HolyTouch));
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
    assert_eq!(game.resource::<Aiming>().0, Some(SpellId::Thrust));
}

#[test]
fn alone_one_writes_only_commands() {
    let mut game = start_playing();
    let say = |game: &mut Game, text: &str| {
        game.press(KeyCode::Enter);
        assert!(game.shows("Comando: _"));
        game.write(text);
        game.press(KeyCode::Enter);
        game.steps(5);
    };
    say(&mut game, "ciao");
    assert!(game.shows("Da soli non ti legge nessuno"));
    say(&mut game, "/inivte Anna");
    assert!(game.shows("Il comando /inivte non esiste"));
    say(&mut game, "/spawn goblin 2");
    assert!(is_seen(&mut game, "Goblin creati: 2"));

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
    let transform = game.get::<UiGlobalTransform>(entity);
    Rect::from_center_size(transform.translation, transform.matrix2.abs() * node.size())
}

#[test]
fn inventory_and_map_fit_together() {
    let mut game = start_playing();
    game.press(KeyCode::KeyI);
    let slot = game.slot(Place::Equipped(Slot::Helmet));
    game.click(slot, MouseButton::Left);
    game.steps(3);
    let world = game.app.world_mut();
    let slots: Vec<Entity> = world
        .query_filtered::<Entity, With<ItemSlot>>()
        .iter(world)
        .collect();
    assert!(!slots.is_empty());
    for slot in slots {
        check_window(&mut game, slot, Vec2::new(1280.0, 720.0));
    }
}

/// The window around an entity is whole on the screen, and does not cover the
/// map.
fn check_window(game: &mut Game, inside: Entity, size: Vec2) {
    let world = game.app.world_mut();
    let map = world
        .query_filtered::<Entity, With<Minimap>>()
        .single(world)
        .unwrap();
    let screen = Rect::from_corners(Vec2::ZERO, size);
    let map = area(game, map);
    assert!(screen.contains(map.min) && screen.contains(map.max));
    // The windows are the ancestors that have a color.
    let mut window = area(game, inside);
    let mut entity = inside;
    while game.has::<ChildOf>(entity) {
        entity = game.get::<ChildOf>(entity).parent();
        if game.get::<BackgroundColor>(entity).0.alpha() > 0.0 {
            window = window.union(area(game, entity));
        }
    }
    assert!(
        window.intersect(map).is_empty(),
        "{window:?} covers {map:?}"
    );
    assert!(
        screen.contains(window.min) && screen.contains(window.max),
        "{window:?} is not in {screen:?}"
    );
}

/// The entity with exactly this text.
fn text_entity(game: &mut Game, text: &str) -> Entity {
    let world = game.app.world_mut();
    world
        .query::<(Entity, &Text)>()
        .iter(world)
        .find(|(_, shown)| shown.0 == text)
        .unwrap_or_else(|| panic!("\"{text}\" is on the screen"))
        .0
}

/// Where a spell can be chosen, on the card of its item.
fn spell_button(game: &mut Game, spell: SpellId) -> Vec2 {
    let world = game.app.world_mut();
    world
        .query::<(&SpellButton, &UiGlobalTransform)>()
        .iter(world)
        .find(|(button, _)| button.0 == spell)
        .unwrap_or_else(|| panic!("{spell:?} can be chosen"))
        .1
        .translation
}

fn click_spell(game: &mut Game, spell: SpellId) {
    let at = spell_button(game, spell);
    game.click(at, MouseButton::Left);
}

/// Clicks exactly this text, when others contain it.
fn click_word(game: &mut Game, text: &str) {
    let entity = text_entity(game, text);
    let at = area(game, entity).center();
    game.click(at, MouseButton::Left);
}

/// Next to a crafter, with their window open.
fn visit(game: &mut Game, npc: NpcId) {
    let city = game.resource::<Map>().city.expect("a city");
    let place = city.place_of(npc).expect("the crafter lives here");
    let player = game.player();
    game.place(player, place.move_towards(START, 1.0));
    game.seconds(0.6);
    let body = game.on_screen(place) - Vec2::Y * 30.0;
    game.click(body, MouseButton::Left);
    game.steps(5);
    assert_eq!(game.get::<AtCrafter>(player), AtCrafter(npc));
}

#[test]
fn a_free_item_is_made_with_the_mouse() {
    let mut game = start_in_city(UVec2::new(1280, 720));
    let player = game.player();
    let npc = NpcId::FreeCrafter;
    visit(&mut game, npc);
    assert!(game.shows(npc.def().trade) && game.shows("Gratis"));

    let bow = text_entity(&mut game, "Arco");
    let list = area(&game, bow).center();
    game.point(list);
    let helmet = ItemId::PlateHelmet;
    // The helmets come after all the weapons.
    for _ in 0..30 {
        let name = text_entity(&mut game, helmet.def().name);
        if area(&game, name).max.y < 500.0 {
            break;
        }
        game.wheel(-3);
    }
    click_word(&mut game, helmet.def().name);
    game.steps(3);
    assert_eq!(game.resource::<CraftingWindow>().chosen, helmet);
    let before = game.get::<Position>(player).0;
    click_word(&mut game, "Crea");
    game.steps(3);
    assert!(game.shows("Nella borsa: 1"));
    let inventory = game.get::<Inventory>(player);
    let (place, made) = inventory.items().find(|(_, it)| it.id == helmet).unwrap();
    assert!(made.created_by.is_some());
    // Clicks on the window never reach the world behind it.
    assert_eq!(game.get::<Position>(player).0, before);

    // Esc closes one thing at a time.
    game.press(KeyCode::Escape);
    game.steps(3);
    assert!(!game.has::<AtCrafter>(player) && !game.shows("Ricetta"));
    assert!(!game.resource::<SettingsWindow>().is_open);
    game.press(KeyCode::Escape);
    assert!(game.resource::<SettingsWindow>().is_open);
    game.press(KeyCode::Escape);
    game.press(KeyCode::KeyI);
    let made = game.slot(place);
    game.click(made, MouseButton::Left);
    game.steps(3);
    assert!(game.shows("Creato da te"));

    // The two windows take the same space: one closes the other.
    game.set(player, AtCrafter(npc));
    game.steps(3);
    assert!(!game.resource::<InventoryWindow>().is_open && game.shows("Ricetta"));
    game.press(KeyCode::KeyI);
    game.steps(3);
    assert!(game.resource::<InventoryWindow>().is_open && !game.shows("Ricetta"));
    assert!(!game.has::<AtCrafter>(player));
}

#[test]
fn a_crafter_takes_the_materials_of_the_chosen_tier() {
    let mut game = start_in_city(UVec2::new(1280, 720));
    let player = game.player();
    for (material, count) in [(ItemId::Iron, 8), (ItemId::DarkWood, 2)] {
        let pile = Item::stack(material, count);
        assert!(game.inventory(player).add(pile));
    }
    visit(&mut game, NpcId::Crafter);
    assert_eq!(game.resource::<CraftingWindow>().chosen, ItemId::Sword);
    assert!(game.shows("ne hai 0 di 8") && game.shows("Ti mancano dei materiali"));
    let before = game.get::<Inventory>(player);
    click_word(&mut game, "Crea");
    game.steps(3);
    assert_eq!(game.get::<Inventory>(player), before);

    click_word(&mut game, "T2");
    game.steps(3);
    assert!(game.shows("ne hai 8 di 8") && game.shows("ne hai 2 di 2"));
    click_word(&mut game, "Crea");
    game.steps(3);
    let inventory = game.get::<Inventory>(player);
    assert_eq!(inventory.count(ItemId::Sword2), 1);
    assert_eq!(inventory.count(ItemId::Iron), 0);
    assert!(game.shows("ne hai 0 di 8"));

    // Another item is read at the same tier.
    click_word(&mut game, "Arco");
    assert_eq!(game.resource::<CraftingWindow>().chosen, ItemId::Bow2);
}

#[test]
fn a_horse_is_bought_with_the_mouse() {
    let mut game = start_in_city(UVec2::new(1280, 720));
    let player = game.player();
    let npc = NpcId::Stableman;
    visit(&mut game, npc);
    // The sword that was chosen before is not his: here is what he has.
    for text in [
        npc.def().trade,
        "+70% velocità",
        "200 Gold",
        "ne hai 1.000 Gold",
    ] {
        assert!(game.shows(text), "{text}");
    }
    assert!(!game.shows("Ricetta"));
    click_word(&mut game, "Compra");
    game.steps(3);
    assert!(game.shows("Nella borsa: 1") && game.shows("ne hai 800 Gold"));
    assert_eq!(game.get::<Gold>(player), Gold(800));

    game.set(player, Gold(199));
    game.steps(3);
    assert!(game.shows("Non hai abbastanza Gold"));
    click_word(&mut game, "Compra");
    game.steps(3);
    assert_eq!(game.get::<Gold>(player), Gold(199));
    assert_eq!(game.inventory(player).count(ItemId::Horse), 1);
}

#[test]
fn a_horse_is_bought_with_the_mouse() {
    let mut game = start_in_city(UVec2::new(1280, 720));
    let player = game.player();
    let npc = NpcId::Stableman;
    visit(&mut game, npc);
    // The sword that was chosen before is not his: here is what he has.
    for text in [
        npc.def().trade,
        "+70% velocità",
        "200 Gold",
        "ne hai 1.000 Gold",
    ] {
        assert!(game.shows(text), "{text}");
    }
    assert!(!game.shows("Ricetta"));
    click_word(&mut game, "Compra");
    game.steps(3);
    assert!(game.shows("Nella borsa: 1") && game.shows("ne hai 800 Gold"));
    assert_eq!(game.get::<Gold>(player), Gold(800));

    game.set(player, Gold(199));
    game.steps(3);
    assert!(game.shows("Non hai abbastanza Gold"));
    click_word(&mut game, "Compra");
    game.steps(3);
    assert_eq!(game.get::<Gold>(player), Gold(199));
    assert_eq!(game.inventory(player).count(ItemId::Horse), 1);
}

#[test]
fn who_falls_is_told_where_everything_is() {
    let mut game = start_playing();
    let player = game.player();
    // Dead for good, not only knocked out.
    game.set(player, Dead);
    game.set_health(player, 0.0);
    game.steps(5);
    assert!(game.shows("Sei morto") && game.shows("resta a terra per 3 minuti"));
    assert!(game.shows("Rinasci"));
}

#[test]
fn who_falls_is_told_where_everything_is() {
    let mut game = start_playing();
    let player = game.player();
    game.set_health(player, 0.0);
    game.steps(5);
    assert!(game.shows("Ti risvegli tra") && game.shows("resta a terra per 3 minuti"));
}

#[test]
fn the_window_of_a_crafter_fits_in_small_screens_too() {
    for size in [UVec2::new(1280, 720), UVec2::new(640, 360)] {
        let mut game = start_in_city(size);
        // The longest recipe.
        game.resource_mut::<CraftingWindow>().chosen = ItemId::DragonSpear;
        visit(&mut game, NpcId::Crafter);
        for text in ["X", "Crea"] {
            let inside = text_entity(&mut game, text);
            check_window(&mut game, inside, size.as_vec2());
        }
    }
}

/// In front of a merchant, with the screen of who plays with others. The rules
/// run here as well, in place of the server: they stop only for who is online.
fn start_at_market(size: UVec2) -> Game {
    let mut game = start_in_city(size);
    game.app
        .add_systems(FixedFirst, |mut commands: Commands| {
            commands.remove_resource::<Online>();
        })
        .add_systems(FixedLast, |mut commands: Commands| {
            commands.insert_resource(Online);
        });
    game.steps(5);
    // Nobody becomes online with a window already open.
    visit(&mut game, NpcId::Merchant);
    game
}

/// Somebody who is not playing sells wood at 5 and asks for more at 4.
fn fill_market(game: &mut Game) {
    let mut who = Customer {
        id: 99,
        market: MarketId::Market,
        rate: Rate::of_sales(MarketId::Market),
        inventory: Inventory::empty(),
        gold: Gold(1000),
    };
    let kind = ItemId::LightWood;
    assert!(who.inventory.add(Item::stack(kind, 20)));
    let mut ledger = Ledger::default();
    let mut exchange = game.resource_mut::<Exchange>();
    let goods = Goods::Pieces { kind, count: 20 };
    exchange
        .place_sale(&mut who, goods, 5, now(), &mut ledger)
        .unwrap();
    exchange
        .place_request(&mut who, kind, 8, 4, now(), &mut ledger)
        .unwrap();
    // Until the next prices arrive.
    game.seconds(0.7);
}

/// Writes in the field that comes after this title.
fn fill(game: &mut Game, title: &str, text: &str) {
    let title = text_entity(game, title);
    let title = area(game, title);
    let field = Vec2::new(title.max.x + 25.0, title.center().y);
    game.click(field, MouseButton::Left);
    game.write(text);
}

/// Where an item of the bag is, in the window of the market.
fn bag_slot(game: &mut Game, kind: ItemId) -> Vec2 {
    let player = game.player();
    let inventory = game.get::<Inventory>(player);
    let holds = |index: usize| {
        let item = inventory.get(Place::Bag(index), &Chest::default());
        item.is_some_and(|item| item.id == kind)
    };
    let world = game.app.world_mut();
    world
        .query::<(&BagSlot, &UiGlobalTransform)>()
        .iter(world)
        .find(|(slot, _)| holds(slot.0))
        .expect("the item is on the screen")
        .1
        .translation
}

/// Moves the prices of the market until this text is whole on the screen, and
/// returns the texts that can be read there.
fn reach(game: &mut Game, text: &str) -> Vec<String> {
    for _ in 0..10 {
        let entity = text_entity(game, text);
        let at = area(game, entity);
        if at.max.y < 598.0 {
            break;
        }
        game.point(Vec2::new(at.center().x, 400.0));
        game.wheel(-1);
    }
    let world = game.app.world_mut();
    let mut texts = world.query::<&Text>();
    texts.iter(world).map(|text| text.0.clone()).collect()
}

#[test]
fn what_the_market_shows_is_what_happens() {
    let mut game = start_at_market(UVec2::new(1280, 720));
    let player = game.player();
    let wood = ItemId::LightWood;
    let had = game.get::<Inventory>(player).count(wood);
    // Only the players fill the market: there is nothing until somebody sells.
    assert!(game.shows("Nessun giocatore vende qualcosa adesso"));
    assert!(!game.shows("Legno chiaro") && !game.shows("Arco 2"));
    fill_market(&mut game);
    assert!(game.shows("Legno chiaro") && !game.shows("Arco 2"));

    // Who asks for something can choose among everything.
    click_word(&mut game, "Ordina");
    game.steps(3);
    assert!(game.shows("Arco 2"));
    fill(&mut game, "Cerca", "legno chiaro");
    assert!(game.shows("legno chiaro_") && !game.shows("Arco 2"));

    // Buying: the button is worth the total that is written.
    click_word(&mut game, "Compra");
    game.steps(3);
    click_word(&mut game, "Legno chiaro");
    game.steps(5);
    assert!(game.shows("20 a 5") && game.shows("8 a 4"));
    click_word(&mut game, "+10");
    game.steps(3);
    let before = game.get::<Gold>(player).0;
    let texts = reach(&mut game, "Compra subito");
    click_word(&mut game, "Compra subito");
    game.steps(5);
    let paid = before - game.get::<Gold>(player).0;
    assert_eq!(paid, 50);
    assert!(texts.contains(&gold_text(paid)), "{texts:?}");
    assert_eq!(game.get::<Inventory>(player).count(wood), had + 10);
    assert!(game.shows("Fatto: pezzi: 10"));

    // Selling starts from the bag. Then one decides how.
    click_word(&mut game, "Vendi");
    game.steps(3);
    let pile = bag_slot(&mut game, wood);
    game.click(pile, MouseButton::Left);
    game.seconds(0.7);
    click_word(&mut game, "Tutti");
    game.steps(3);
    assert!(!game.shows("Conferma la vendita") && !game.shows("Metti in vendita"));

    // At once: somebody wants eight, and the fees are taken away.
    click_word(&mut game, "Vendi subito");
    game.steps(3);
    let before = game.get::<Gold>(player).0;
    let texts = reach(&mut game, "Conferma la vendita");
    click_word(&mut game, "Conferma la vendita");
    game.steps(5);
    let received = game.get::<Gold>(player).0 - before;
    // Eight at 4, less a fee between 3% and 5%.
    assert_eq!(received, 30);
    assert!(texts.contains(&gold_text(received)), "{texts:?}");
    assert_eq!(game.get::<Inventory>(player).count(wood), had + 2);

    // An order takes the wood and its own fee now.
    game.seconds(0.7);
    assert!(game.shows("Nessuno lo vuole comprare adesso."));
    reach(&mut game, "Ordine di vendita");
    click_word(&mut game, "Ordine di vendita");
    game.steps(3);
    reach(&mut game, "Chiedi a pezzo");
    fill(&mut game, "Chiedi a pezzo", "150");
    game.press(KeyCode::Enter);
    let before = game.get::<Gold>(player).0;
    let texts = reach(&mut game, "Metti in vendita");
    click_word(&mut game, "Metti in vendita");
    game.steps(5);
    let paid = before - game.get::<Gold>(player).0;
    assert_eq!(paid, (150 * (u64::from(had) + 2)).div_ceil(100));
    assert!(texts.contains(&gold_text(paid)), "{texts:?}");
    assert_eq!(game.get::<Inventory>(player).count(wood), 0);

    // Who changes idea finds the wood among the things to collect.
    click_word(&mut game, "I miei ordini 1");
    game.steps(3);
    click_word(&mut game, "Annulla");
    game.steps(5);
    click_word(&mut game, "Ritiri 1");
    game.steps(3);
    click_word(&mut game, "Ritira tutto");
    game.steps(5);
    assert!(game.shows("Niente da ritirare"));
    assert_eq!(game.get::<Inventory>(player).count(wood), had + 2);
}

#[test]
fn who_writes_at_the_market_does_not_play() {
    let mut game = start_at_market(UVec2::new(1280, 720));
    let player = game.player();
    fill_market(&mut game);
    fill(&mut game, "Cerca", "qwei");
    assert!(game.shows("qwei_"));
    assert_eq!(game.resource::<Aiming>().0, None);
    assert!(!game.resource::<InventoryWindow>().is_open);
    assert!(game.shows("Niente da mostrare"));
    game.press(KeyCode::Backspace);
    assert!(game.shows("qwe_"));

    // Enter leaves the field, and does not open the chat.
    game.press(KeyCode::Enter);
    assert!(!game.shows("qwe_") && !game.shows("Globale: _"));

    // Esc closes one thing at a time.
    fill(&mut game, "Cerca", "e");
    assert!(game.shows("qwee_"));
    game.press(KeyCode::Escape);
    assert!(game.has::<AtCrafter>(player) && !game.shows("qwee_"));
    game.press(KeyCode::Escape);
    game.steps(3);
    assert!(!game.has::<AtCrafter>(player) && !game.shows("Cerca"));
    assert!(!game.resource::<SettingsWindow>().is_open);
    game.press(KeyCode::Escape);
    assert!(game.resource::<SettingsWindow>().is_open);
}

#[test]
fn the_window_of_the_market_fits_in_small_screens_too() {
    for size in [UVec2::new(1280, 720), UVec2::new(640, 360)] {
        let mut game = start_at_market(size);
        for text in ["X", "Cerca", "Scegli un oggetto dalla lista"] {
            let inside = text_entity(&mut game, text);
            check_window(&mut game, inside, size.as_vec2());
        }
        click_word(&mut game, "Vendi");
        game.steps(3);
        let inside = text_entity(&mut game, "Scegli un oggetto dalla borsa");
        check_window(&mut game, inside, size.as_vec2());
    }
}

#[test]
fn there_is_no_market_alone() {
    let mut game = start_in_city(UVec2::new(1280, 720));
    visit(&mut game, NpcId::Merchant);
    assert!(game.shows("solo nel mondo condiviso") && !game.shows("Cerca"));
}

/// In front of a merchant, with the screen of who plays with others. The rules
/// run here as well, in place of the server: they stop only for who is online.
fn start_at_market(size: UVec2) -> Game {
    let mut game = start_in_city(size);
    visit(&mut game, NpcId::Merchant);
    game.app
        .add_systems(FixedFirst, |mut commands: Commands| {
            commands.remove_resource::<Online>();
        })
        .add_systems(FixedLast, |mut commands: Commands| {
            commands.insert_resource(Online);
        });
    game.steps(5);
    game
}

/// Somebody who is not playing sells wood at 5 and asks for more at 4.
fn fill_market(game: &mut Game) {
    let mut who = Customer {
        id: 99,
        market: MarketId::Market,
        rate: Rate::of_sales(MarketId::Market),
        inventory: Inventory::empty(),
        gold: Gold(1000),
    };
    let kind = ItemId::LightWood;
    assert!(who.inventory.add(Item::stack(kind, 20)));
    let mut ledger = Ledger::default();
    let mut exchange = game.resource_mut::<Exchange>();
    let goods = Goods::Pieces { kind, count: 20 };
    exchange
        .place_sale(&mut who, goods, 5, now(), &mut ledger)
        .unwrap();
    exchange
        .place_request(&mut who, kind, 8, 4, now(), &mut ledger)
        .unwrap();
    // Until the next prices arrive.
    game.seconds(0.7);
}

/// Writes in the field that comes after this title.
fn fill(game: &mut Game, title: &str, text: &str) {
    let title = text_entity(game, title);
    let title = area(game, title);
    let field = Vec2::new(title.max.x + 25.0, title.center().y);
    game.click(field, MouseButton::Left);
    game.write(text);
}

/// Where an item of the bag is, in the window of the market.
fn bag_slot(game: &mut Game, kind: ItemId) -> Vec2 {
    let player = game.player();
    let inventory = game.get::<Inventory>(player);
    let holds = |index: usize| {
        let item = inventory.get(Place::Bag(index), &Chest::default());
        item.is_some_and(|item| item.id == kind)
    };
    let world = game.app.world_mut();
    world
        .query::<(&BagSlot, &UiGlobalTransform)>()
        .iter(world)
        .find(|(slot, _)| holds(slot.0))
        .expect("the item is on the screen")
        .1
        .translation
}

/// Moves the prices of the market until this text is whole on the screen, and
/// returns the texts that can be read there.
fn reach(game: &mut Game, text: &str) -> Vec<String> {
    for _ in 0..10 {
        let entity = text_entity(game, text);
        let at = area(game, entity);
        if at.max.y < 598.0 {
            break;
        }
        game.point(Vec2::new(at.center().x, 400.0));
        game.wheel(-1);
    }
    let world = game.app.world_mut();
    let mut texts = world.query::<&Text>();
    texts.iter(world).map(|text| text.0.clone()).collect()
}

#[test]
fn what_the_market_shows_is_what_happens() {
    let mut game = start_at_market(UVec2::new(1280, 720));
    let player = game.player();
    let wood = ItemId::LightWood;
    let had = game.get::<Inventory>(player).count(wood);
    // Only the players fill the market: there is nothing until somebody sells.
    assert!(game.shows("Nessun giocatore vende qualcosa adesso"));
    assert!(!game.shows("Legno chiaro") && !game.shows("Arco 2"));
    fill_market(&mut game);
    assert!(game.shows("Legno chiaro") && !game.shows("Arco 2"));

    // Who asks for something can choose among everything.
    click_word(&mut game, "Ordina");
    game.steps(3);
    assert!(game.shows("Arco 2"));
    fill(&mut game, "Cerca", "legno chiaro");
    assert!(game.shows("legno chiaro_") && !game.shows("Arco 2"));

    // Buying: the button is worth the total that is written.
    click_word(&mut game, "Compra");
    game.steps(3);
    click_word(&mut game, "Legno chiaro");
    game.steps(5);
    assert!(game.shows("20 a 5") && game.shows("8 a 4"));
    click_word(&mut game, "+10");
    game.steps(3);
    let before = game.get::<Gold>(player).0;
    let texts = reach(&mut game, "Compra subito");
    click_word(&mut game, "Compra subito");
    game.steps(5);
    let paid = before - game.get::<Gold>(player).0;
    assert_eq!(paid, 50);
    assert!(texts.contains(&gold_text(paid)), "{texts:?}");
    assert_eq!(game.get::<Inventory>(player).count(wood), had + 10);
    assert!(game.shows("Fatto: pezzi: 10"));

    // Selling starts from the bag. Then one decides how.
    click_word(&mut game, "Vendi");
    game.steps(3);
    let pile = bag_slot(&mut game, wood);
    game.click(pile, MouseButton::Left);
    game.seconds(0.7);
    click_word(&mut game, "Tutti");
    game.steps(3);
    assert!(!game.shows("Conferma la vendita") && !game.shows("Metti in vendita"));

    // At once: somebody wants eight, and the fees are taken away.
    click_word(&mut game, "Vendi subito");
    game.steps(3);
    let before = game.get::<Gold>(player).0;
    let texts = reach(&mut game, "Conferma la vendita");
    click_word(&mut game, "Conferma la vendita");
    game.steps(5);
    let received = game.get::<Gold>(player).0 - before;
    // Eight at 4, less a fee between 3% and 5%.
    assert_eq!(received, 30);
    assert!(texts.contains(&gold_text(received)), "{texts:?}");
    assert_eq!(game.get::<Inventory>(player).count(wood), had + 2);

    // An order takes the wood and its own fee now.
    game.seconds(0.7);
    assert!(game.shows("Nessuno lo vuole comprare adesso."));
    reach(&mut game, "Ordine di vendita");
    click_word(&mut game, "Ordine di vendita");
    game.steps(3);
    reach(&mut game, "Chiedi a pezzo");
    fill(&mut game, "Chiedi a pezzo", "150");
    game.press(KeyCode::Enter);
    let before = game.get::<Gold>(player).0;
    let texts = reach(&mut game, "Metti in vendita");
    click_word(&mut game, "Metti in vendita");
    game.steps(5);
    let paid = before - game.get::<Gold>(player).0;
    assert_eq!(paid, (150 * (u64::from(had) + 2)).div_ceil(100));
    assert!(texts.contains(&gold_text(paid)), "{texts:?}");
    assert_eq!(game.get::<Inventory>(player).count(wood), 0);

    // Who changes idea finds the wood among the things to collect.
    click_word(&mut game, "I miei ordini 1");
    game.steps(3);
    click_word(&mut game, "Annulla");
    game.steps(5);
    click_word(&mut game, "Ritiri 1");
    game.steps(3);
    click_word(&mut game, "Ritira tutto");
    game.steps(5);
    assert!(game.shows("Niente da ritirare"));
    assert_eq!(game.get::<Inventory>(player).count(wood), had + 2);
}

#[test]
fn who_writes_at_the_market_does_not_play() {
    let mut game = start_at_market(UVec2::new(1280, 720));
    let player = game.player();
    fill_market(&mut game);
    fill(&mut game, "Cerca", "qwei");
    assert!(game.shows("qwei_"));
    assert_eq!(game.resource::<Aiming>().0, None);
    assert!(!game.resource::<InventoryWindow>().is_open);
    assert!(game.shows("Niente da mostrare"));
    game.press(KeyCode::Backspace);
    assert!(game.shows("qwe_"));

    // Enter leaves the field, and does not open the chat.
    game.press(KeyCode::Enter);
    assert!(!game.shows("qwe_") && !game.shows("Globale: _"));

    // Esc closes one thing at a time.
    fill(&mut game, "Cerca", "e");
    assert!(game.shows("qwee_"));
    game.press(KeyCode::Escape);
    assert!(game.has::<AtCrafter>(player) && !game.shows("qwee_"));
    game.press(KeyCode::Escape);
    game.steps(3);
    assert!(!game.has::<AtCrafter>(player) && !game.shows("Cerca"));
    assert!(!game.resource::<SettingsWindow>().is_open);
    game.press(KeyCode::Escape);
    assert!(game.resource::<SettingsWindow>().is_open);
}

#[test]
fn the_window_of_the_market_fits_in_small_screens_too() {
    for size in [UVec2::new(1280, 720), UVec2::new(640, 360)] {
        let mut game = start_at_market(size);
        for text in ["X", "Cerca", "Scegli un oggetto dalla lista"] {
            let inside = text_entity(&mut game, text);
            check_window(&mut game, inside, size.as_vec2());
        }
        click_word(&mut game, "Vendi");
        game.steps(3);
        let inside = text_entity(&mut game, "Scegli un oggetto dalla borsa");
        check_window(&mut game, inside, size.as_vec2());
    }
}

#[test]
fn there_is_no_market_alone() {
    let mut game = start_in_city(UVec2::new(1280, 720));
    visit(&mut game, NpcId::Merchant);
    assert!(game.shows("solo nel mondo condiviso") && !game.shows("Cerca"));
}

#[test]
fn the_border_of_the_city_is_announced() {
    let mut game = start_in_city(UVec2::new(1280, 720));
    let player = game.player();
    assert!(is_seen(&mut game, "Città") && is_seen(&mut game, "Zona sicura"));
    assert!(!game.shows("Entri in città"));
    game.place(player, START + Vec2::X * 25.0);
    game.steps(3);
    assert!(game.shows("Esci dalla città"));
    assert!(!is_seen(&mut game, "Città") && !is_seen(&mut game, "Zona sicura"));
    game.place(player, START);
    game.steps(3);
    assert!(game.shows("Entri in città"));
}

/// Puts a tree on the first tile, from a distance on, where it is as wanted: it
/// depends only on the place whether it is a giant.
fn plant(game: &mut Game, from: i32, is_giant: bool) -> IVec2 {
    let mut map = game.resource_mut::<Map>();
    for x in from..from + 150 {
        let at = tile_of(START) + IVec2::X * x;
        let tile = map.tile_mut(at).expect("inside the map");
        tile.set_zone(Zone::Meadow);
        tile.set_prop(Some(Prop::Oak));
        if map.is_giant(at) == is_giant {
            return at;
        }
        map.tile_mut(at).expect("still there").set_prop(None);
    }
    panic!("there is always one");
}

#[test]
fn the_left_button_gathers_and_the_right_one_walks() {
    let mut game = start();
    let tree = plant(&mut game, 3, false);
    // Far enough not to cover the other one.
    let giant = plant(&mut game, 40, true);
    game.click_text("Play");
    game.steps(5);
    let player = game.player();
    let near = |game: &mut Game, at: IVec2| {
        game.place(player, tile_center(at) + Vec2::splat(2.0));
        game.seconds(0.6);
        game.on_screen(tile_center(at)) - Vec2::Y * 24.0
    };

    let trunk = near(&mut game, tree);
    let before = game.get::<Position>(player).0;
    game.click(trunk, MouseButton::Right);
    assert_eq!(game.get::<Order>(player), Order::None);
    game.seconds(0.5);
    assert!(!game.has::<Gathering>(player));
    assert_ne!(game.get::<Position>(player).0, before);

    let trunk = near(&mut game, tree);
    game.click(trunk, MouseButton::Left);
    game.seconds(3.5);
    assert!(game.has::<Gathering>(player));
    assert!(game.inventory(player).count(ItemId::LightWood) > 0);

    // Why nothing happens is written.
    let mut full = Inventory::default();
    while full.add(Item::new(ItemId::Bow)) {}
    game.set(player, full);
    game.press(KeyCode::KeyS);
    game.click(trunk, MouseButton::Left);
    assert!(game.shows("La borsa è piena"));
    game.set(player, Inventory::default());
    let world = game.app.world_mut();
    for mut deposit in world.query::<&mut Deposit>().iter_mut(world) {
        deposit.left = 0;
    }
    game.steps(3);
    // Only the lowest part is still there.
    let stump = game.on_screen(tile_center(tree));
    game.click(stump, MouseButton::Left);
    assert!(game.shows("Non è rimasto niente"));
    let trunk = near(&mut game, giant);
    game.click(trunk, MouseButton::Left);
    assert!(game.shows("Questo albero è troppo grande"));
    assert_eq!(game.get::<Order>(player), Order::None);
}

#[test]
fn a_better_tree_asks_for_an_axe() {
    let mut game = start();
    let tree = plant(&mut game, 3, false);
    let mut map = game.resource_mut::<Map>();
    let tile = map.tile_mut(tree).expect("inside the map");
    tile.set_zone(Zone::Forest);
    game.click_text("Play");
    game.steps(5);
    let player = game.player();
    game.place(player, tile_center(tree) + Vec2::splat(2.0));
    game.seconds(0.6);
    let trunk = game.on_screen(tile_center(tree)) - Vec2::Y * 24.0;

    game.click(trunk, MouseButton::Left);
    assert!(game.shows("Serve un'ascia di tier 1 o superiore"));
    assert_eq!(game.get::<Order>(player), Order::None);

    let mut inventory = Inventory::default();
    assert!(inventory.put(Place::Equipped(Slot::Tool), Item::new(ItemId::Axe)));
    game.set(player, inventory);
    game.steps(2);
    game.click(trunk, MouseButton::Left);
    game.seconds(1.5);
    assert!(game.has::<Gathering>(player));
}

#[test]
fn an_item_dragged_out_is_destroyed_only_after_a_yes() {
    let mut game = start_playing();
    let player = game.player();
    let wood = ItemId::LightWood;
    assert!(game.inventory(player).add(Item::stack(wood, 5)));
    game.press(KeyCode::KeyI);
    let (pile, outside) = (game.slot(Place::Bag(2)), Vec2::new(200.0, 300.0));
    let question = "Vuoi distruggere Legno chiaro (5 pezzi)?";
    assert!(is_seen(&mut game, "5"), "the pieces are on the icon");

    // On the window, but not on a slot.
    let title = text_entity(&mut game, "Inventario");
    let title = area(&game, title).center();
    game.drag(pile, title);
    game.steps(3);
    assert!(!game.shows(question));

    game.drag(pile, outside);
    game.steps(3);
    assert!(game.shows(question));
    // The world does not hear what happens in the meantime.
    game.click(outside, MouseButton::Right);
    game.seconds(0.3);
    assert_eq!(game.get::<Position>(player).0, START);
    game.press(KeyCode::Escape);
    assert!(!game.shows(question));
    assert!(game.resource::<InventoryWindow>().is_open);

    for (answer, left) in [("No", 5), ("Sì", 0)] {
        game.drag(pile, outside);
        game.steps(3);
        click_word(&mut game, answer);
        game.steps(3);
        assert!(!game.shows(question));
        assert_eq!(game.inventory(player).count(wood), left, "{answer}");
    }

    // What is worn cannot change in a fight.
    game.set(player, InCombat::default());
    let helmet = game.slot(Place::Equipped(Slot::Helmet));
    game.drag(helmet, outside);
    game.steps(3);
    assert!(!game.shows("Vuoi distruggere"));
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
    click_spell(&mut game, SpellId::Purify);
    let player = game.player();
    let inventory = game.get::<Inventory>(player);
    let chosen = inventory.get(head, &Chest::default()).unwrap().spell(0);
    assert_eq!(chosen, Some(SpellId::Purify));

    // Clicks on the windows never reach the world behind them.
    assert!(game.get::<Position>(player).0.distance(START) < 0.01);

    game.press(KeyCode::Escape);
    assert!(!game.resource::<InventoryWindow>().is_open);
}

#[test]
fn take_the_scales_from_the_chest() {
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
    let scales = ItemId::DragonScale;
    assert_eq!(item(&mut game, Place::Bag(4)), Some(scales));
    assert_eq!(item(&mut game, Place::Chest(0)), None);
    assert_eq!(game.inventory(player).count(scales), u32::from(SCALES));

    // Nobody can wear them: the right button does nothing.
    game.steps(3);
    let scales_at = game.slot(Place::Bag(4));
    game.click(scales_at, MouseButton::Right);
    assert_eq!(item(&mut game, Place::Bag(4)), Some(scales));
    // From the chest it takes, and nothing there can be destroyed.
    let piece = item(&mut game, Place::Chest(1));
    let from = game.slot(Place::Chest(1));
    game.drag(from, Vec2::new(640.0, 12.0));
    game.steps(3);
    assert!(!game.shows("Vuoi distruggere"));
    game.click(from, MouseButton::Right);
    assert_eq!(item(&mut game, Place::Bag(2)), piece);
    assert_eq!(item(&mut game, Place::Chest(1)), None);
}

#[test]
fn a_sack_is_opened_and_emptied_with_the_mouse() {
    let mut game = start_playing();
    let player = game.player();
    let at = START + Vec2::X * 3.0;
    let fallen = Fallen {
        name: "Luca".to_owned(),
        position: at,
        gold: 1234,
        items: vec![
            Item::new(ItemId::PlateHelmet),
            Item::new(ItemId::PlateBoots),
            Item::stack(ItemId::LightWood, 8),
        ],
    };
    let bundle = fallen.into_bundle(65.0);
    let sack = game.app.world_mut().spawn(bundle).id();
    game.steps(5);
    let on_ground = game.on_screen(at) - Vec2::Y * 10.0;
    game.click(on_ground, MouseButton::Left);
    game.seconds(1.5);
    assert!(game.has::<AtSack>(player));
    assert!(game.shows("Sacchetta di Luca") && game.shows("1.234 Gold"));
    // The bag is beside it, and the time goes down by itself.
    assert!(game.shows("Inventario") && game.shows("Sparisce tra 1:0"));
    game.seconds(5.0);
    assert!(game.shows("Sparisce tra 0:5"));

    // The right button takes one thing.
    let world = game.app.world_mut();
    let first = world
        .query::<(&SackSlot, &UiGlobalTransform)>()
        .iter(world)
        .find(|(slot, _)| slot.0 == 0)
        .expect("the slot is on the screen")
        .1
        .translation;
    game.click(first, MouseButton::Right);
    game.steps(3);
    assert_eq!(game.inventory(player).count(ItemId::PlateHelmet), 1);
    assert_eq!(game.inventory(player).count(ItemId::PlateBoots), 0);

    game.click_text("Prendi tutto");
    game.steps(3);
    assert_eq!(game.inventory(player).count(ItemId::PlateBoots), 1);
    assert_eq!(game.inventory(player).count(ItemId::LightWood), 8);
    assert_eq!(game.get::<Gold>(player).0, START_GOLD + 1234);
    assert!(game.app.world().get_entity(sack).is_err());
    assert!(!game.shows("Sacchetta di Luca"));
}

#[test]
fn a_sack_is_opened_and_emptied_with_the_mouse() {
    let mut game = start_playing();
    let player = game.player();
    let at = START + Vec2::X * 3.0;
    let fallen = Fallen {
        name: "Luca".to_owned(),
        position: at,
        gold: 1234,
        items: vec![
            Item::new(ItemId::PlateHelmet),
            Item::new(ItemId::PlateBoots),
            Item::stack(ItemId::LightWood, 8),
        ],
    };
    let bundle = fallen.into_bundle(65.0);
    let sack = game.app.world_mut().spawn(bundle).id();
    game.steps(5);
    let on_ground = game.on_screen(at) - Vec2::Y * 10.0;
    game.click(on_ground, MouseButton::Left);
    game.seconds(1.5);
    assert!(game.has::<AtSack>(player));
    assert!(game.shows("Sacchetta di Luca") && game.shows("1.234 Gold"));
    // The bag is beside it, and the time goes down by itself.
    assert!(game.shows("Inventario") && game.shows("Sparisce tra 1:0"));
    game.seconds(5.0);
    assert!(game.shows("Sparisce tra 0:5"));

    // The right button takes one thing.
    let world = game.app.world_mut();
    let first = world
        .query::<(&SackSlot, &UiGlobalTransform)>()
        .iter(world)
        .find(|(slot, _)| slot.0 == 0)
        .expect("the slot is on the screen")
        .1
        .translation;
    game.click(first, MouseButton::Right);
    game.steps(3);
    assert_eq!(game.inventory(player).count(ItemId::PlateHelmet), 1);
    assert_eq!(game.inventory(player).count(ItemId::PlateBoots), 0);

    game.click_text("Prendi tutto");
    game.steps(3);
    assert_eq!(game.inventory(player).count(ItemId::PlateBoots), 1);
    assert_eq!(game.inventory(player).count(ItemId::LightWood), 8);
    assert_eq!(game.get::<Gold>(player).0, START_GOLD + 1234);
    assert!(game.app.world().get_entity(sack).is_err());
    assert!(!game.shows("Sacchetta di Luca"));
}

#[test]
fn two_quick_clicks_attack_and_a_ground_order_stops_it() {
    let mut game = start_playing();
    let player = game.player();
    let at = START + Vec2::X * 4.0;
    let enemy = game.dummy(ActorKind::Goblin, at);
    game.steps(3);
    let spot = game.on_screen(at) - Vec2::Y * 30.0;
    game.click(spot, MouseButton::Left);
    game.seconds(0.4);
    game.click(spot, MouseButton::Left);
    assert_eq!(game.get::<Order>(player), Order::None);
    game.click(spot, MouseButton::Left);
    assert_eq!(game.get::<Order>(player), Order::Attack(enemy));
    let ground = game.on_screen(START + Vec2::Y * 3.0);
    game.click(ground, MouseButton::Right);
    assert_eq!(game.get::<Order>(player), Order::None);
}

#[test]
fn first_click_attacks_when_chosen_and_the_setting_survives_reload() {
    let mut game = start_playing();
    let player = game.player();
    game.press(KeyCode::Escape);
    game.click_text("1 clic");
    let saved = game.resource::<Settings>().to_text();
    assert!(Settings::parse(&saved).attacks_on_first_click);
    game.press(KeyCode::Escape);
    let at = START + Vec2::X * 4.0;
    let enemy = game.dummy(ActorKind::Goblin, at);
    game.steps(3);
    let spot = game.on_screen(at) - Vec2::Y * 30.0;
    game.click(spot, MouseButton::Left);
    assert_eq!(game.get::<Order>(player), Order::Attack(enemy));
}

#[test]
fn space_chooses_near_the_mouse_then_prefers_the_selection() {
    let mut game = start_playing();
    let player = game.player();
    let at = START + Vec2::X * 4.0;
    let enemy = game.dummy(ActorKind::Goblin, at);
    let other = START + Vec2::Y * 4.0;
    game.dummy(ActorKind::Goblin, other);
    game.steps(3);
    let spot = game.on_screen(at);
    game.point(spot);
    game.press(KeyCode::Space);
    assert_eq!(game.resource::<Selection>().0, Some(enemy));
    assert_eq!(game.get::<Order>(player), Order::Attack(enemy));
    game.press(KeyCode::KeyS);
    let spot = game.on_screen(other);
    game.point(spot);
    game.press(KeyCode::Escape);
    game.press(KeyCode::Space);
    assert_eq!(game.get::<Order>(player), Order::None);
    game.press(KeyCode::Escape);
    game.press(KeyCode::Space);
    assert_eq!(game.get::<Order>(player), Order::Attack(enemy));
}

#[test]
fn space_belongs_to_chat_while_writing() {
    let mut game = start_online();
    let at = START + Vec2::X * 4.0;
    game.dummy(ActorKind::Goblin, at);
    game.steps(3);
    let spot = game.on_screen(at);
    game.point(spot);
    game.press(KeyCode::Enter);
    game.press(KeyCode::Space);
    assert_eq!(game.resource::<Selection>().0, None);
}

#[test]
fn space_reports_an_empty_screen_instead_of_chasing_the_distant_dragon() {
    let mut game = start_playing();
    let spot = game.on_screen(START);
    game.point(spot);
    game.press(KeyCode::Space);
    assert!(game.shows("Nessun nemico da attaccare"));
    assert_eq!(game.resource::<Selection>().0, None);
}

#[test]
fn bow_choices_follow_the_item_and_are_locked_in_combat() {
    use drago_client::{combat::fight::InCombat, items::inventory::SpellKey};

    let mut game = start_playing();
    let player = game.player();
    let hand = Place::Equipped(Slot::Weapon);
    game.press(KeyCode::KeyI);
    let bow = game.slot(Place::Bag(0));
    game.click(bow, MouseButton::Right);
    game.steps(3);
    click_spell(&mut game, SpellId::TripleArrow);
    let inventory = game.get::<Inventory>(player);
    assert_eq!(
        inventory.spell(SpellKey::Q, false),
        Some(SpellId::TripleArrow)
    );
    assert_eq!(inventory.spell(SpellKey::W, false), Some(SpellId::SkyArrow));
    game.steps(3);
    click_spell(&mut game, SpellId::ExplosiveArrows);
    let inventory = game.get::<Inventory>(player);
    assert_eq!(
        inventory.spell(SpellKey::Q, false),
        Some(SpellId::TripleArrow)
    );
    assert_eq!(
        inventory.spell(SpellKey::W, false),
        Some(SpellId::ExplosiveArrows)
    );
    assert_eq!(
        inventory.spell(SpellKey::E, false),
        Some(SpellId::ArrowRain)
    );
    let chosen = inventory.equipped(Slot::Weapon).unwrap();

    let bag = Place::Bag(5);
    let (from, to) = (game.slot(hand), game.slot(bag));
    game.drag(from, to);
    assert_eq!(
        game.inventory(player).get(bag, &Chest::default()),
        Some(chosen)
    );
    game.place(player, ARENA.chest - Vec2::X * 3.0);
    game.set(player, AtChest(ARENA.chest));
    game.steps(4);
    let (from, to) = (game.slot(bag), game.slot(Place::Chest(0)));
    game.drag(from, to);
    assert_eq!(game.resource::<Chest>().items[0], Some(chosen));
    game.steps(3);
    check_tier_mark(&mut game, Place::Chest(0), 1);
    let at = spell_button(&mut game, SpellId::SkyArrow);
    game.point(at);
    assert!(game.shows(SpellId::SkyArrow.def().name));
    assert!(game.shows(&SpellId::SkyArrow.def().describe()));
    click_spell(&mut game, SpellId::PiercingArrow);
    assert_eq!(game.resource::<Chest>().items[0], Some(chosen));

    let (from, to) = (game.slot(Place::Chest(0)), game.slot(hand));
    game.drag(from, to);
    game.set(player, InCombat::default());
    game.steps(3);
    click_spell(&mut game, SpellId::PiercingArrow);
    assert!(game.shows("In combattimento non puoi cambiare spell"));
    assert_eq!(game.inventory(player).equipped(Slot::Weapon), Some(chosen));
}

fn check_tier_mark(game: &mut Game, place: Place, tier: u8) {
    let world = game.app.world_mut();
    let mark = world
        .query::<(Entity, &Text, &ChildOf)>()
        .iter(world)
        .find(|(_, text, parent)| {
            text.0 == tier.to_string()
                && world
                    .get::<ChildOf>(parent.parent())
                    .and_then(|frame| world.get::<ItemSlot>(frame.parent()))
                    .is_some_and(|slot| slot.0 == place)
        })
        .expect("tier on the item icon")
        .0;
    assert!(!area(game, mark).is_empty());
}

#[test]
fn every_item_has_a_card_and_a_tier_mark() {
    let mut game = start_playing();
    let player = game.player();
    game.press(KeyCode::KeyI);
    check_tier_mark(&mut game, Place::Equipped(Slot::Weapon), 1);
    for id in ItemId::ALL {
        // What is bound never goes in the bag.
        let (place, mut inventory) = if id.def().bound {
            (Place::Equipped(Slot::Weapon), Inventory::empty())
        } else {
            (Place::Bag(2), Inventory::default())
        };
        game.resource_mut::<InventoryWindow>().selected = Some(place);
        assert!(inventory.put(place, Item::new(id)));
        game.set(player, inventory);
        game.steps(3);
        let def = id.def();
        assert!(game.shows(def.name));
        // The animals have none.
        let Some(tier) = def.tier else {
            continue;
        };
        check_tier_mark(&mut game, place, tier);
        assert!(game.shows(&format!("Tier {tier}")));
        if let Some(attack) = def.attack {
            assert!(game.shows(&attack.describe()));
        }
        let world = game.app.world_mut();
        let buttons: Vec<(SpellId, Entity)> = world
            .query::<(&SpellButton, Entity)>()
            .iter(world)
            .map(|(button, entity)| (button.0, entity))
            .collect();
        let title = world
            .query::<(&Text, &ChildOf)>()
            .iter(world)
            .find(|(text, _)| text.starts_with("Tier "))
            .unwrap()
            .1
            .parent();
        // The title is inside the ribbon, not the full item card.
        let ribbon = game.get::<ChildOf>(title).parent();
        let card = game.get::<ChildOf>(ribbon).parent();
        let screen = Rect::new(0.0, 0.0, 1280.0, 720.0);
        let bounds = area(&game, card);
        assert!(
            screen.contains(bounds.min) && screen.contains(bounds.max),
            "{id:?}"
        );
        // Every spell can be chosen, however many there are in a row.
        for spell in def.all_spells() {
            let (_, button) = buttons
                .iter()
                .find(|(shown, _)| *shown == spell)
                .unwrap_or_else(|| panic!("{id:?} offers {spell:?}"));
            let button = area(&game, *button);
            assert!(
                bounds.contains(button.min) && bounds.contains(button.max) && button.width() > 40.0,
                "{spell:?} of {id:?}"
            );
        }
        if let Some(first) = def.all_spells().next() {
            assert!(game.shows(first.def().name));
        }
    }
}

#[test]
fn inventory_info_button_toggles_stats() {
    use drago_client::ui::stats::StatsWindow;

    let mut game = start_playing();
    game.press(KeyCode::KeyI);
    assert!(!game.resource::<StatsWindow>().is_open);
    for expected in [true, false] {
        let world = game.app.world_mut();
        let at = world
            .query::<(&Text, &UiGlobalTransform)>()
            .iter(world)
            .find(|(text, _)| text.0 == "i")
            .unwrap()
            .1
            .translation;
        game.click(at, MouseButton::Left);
        assert_eq!(game.resource::<StatsWindow>().is_open, expected);
    }
}

/// Inside of our own badge.
const PROFILE: Vec2 = Vec2::new(40.0, 40.0);

#[test]
fn a_click_on_the_profile_opens_the_sheet_in_the_middle() {
    use drago_client::ui::stats::StatsWindow;

    let mut game = start_playing();
    let player = game.player();
    let is_open = |game: &Game| game.resource::<StatsWindow>().is_open;
    // The panel, whose parent is as large as the screen.
    let sheet = |game: &mut Game| {
        let mut panel = text_entity(game, "0 Fama");
        while game.has::<ChildOf>(game.get::<ChildOf>(panel).parent()) {
            panel = game.get::<ChildOf>(panel).parent();
        }
        area(game, panel)
    };
    assert!(!game.shows("0 Fama"));
    game.click(PROFILE, MouseButton::Left);
    game.steps(3);
    assert!(is_open(&game));
    let middle = sheet(&mut game).center();
    assert!(
        (middle - Vec2::new(640.0, 360.0)).length() < 2.0,
        "{middle}"
    );
    for text in [
        "Avventuriero",
        "0 Fama",
        &gold_text(START_GOLD),
        "Attacco",
        "Magia",
        "Difesa",
        "Movimento",
    ] {
        assert!(is_seen(&mut game, text), "{text}");
    }
    let inside = text_entity(&mut game, "0 Fama");
    check_window(&mut game, inside, Vec2::new(1280.0, 720.0));

    // What changes is written at once.
    game.set(player, Fame(1_250_300));
    game.steps(3);
    assert!(is_seen(&mut game, "1.250.300 Fama"));
    game.set(player, Fame(0));
    game.steps(3);

    // The inventory needs the room.
    game.press(KeyCode::KeyI);
    game.steps(3);
    assert!(sheet(&mut game).min.x < 20.0);
    game.press(KeyCode::KeyI);
    game.steps(3);

    game.click(PROFILE, MouseButton::Left);
    assert!(!is_open(&game), "the same click closes it");
    game.click(PROFILE, MouseButton::Right);
    assert!(!is_open(&game));
    game.click(PROFILE, MouseButton::Left);
    game.press(KeyCode::Escape);
    assert!(!is_open(&game));
    assert!(!game.resource::<SettingsWindow>().is_open);

    game.seconds(0.5);
    assert_eq!(game.get::<Position>(player).0, START, "nobody walked");
    assert_eq!(game.get::<Order>(player), Order::None);
}

#[test]
fn the_sheet_fits_in_small_screens_too() {
    use drago_client::ui::stats::StatsWindow;

    for size in [UVec2::new(1024, 600), UVec2::new(1024, 768)] {
        let mut game = start_in_city(size);
        game.resource_mut::<StatsWindow>().is_open = true;
        game.steps(5);
        let inside = text_entity(&mut game, "0 Fama");
        check_window(&mut game, inside, size.as_vec2());
    }
}

#[test]
fn an_elixir_is_used_from_its_card() {
    let mut game = start_playing();
    let player = game.player();
    assert!(
        game.inventory(player)
            .add(Item::stack(ItemId::FameElixir, 2))
    );
    let bag = game.get::<Inventory>(player);
    let place_of = |id| {
        let is_there =
            |(place, item): &(Place, Item)| matches!(place, Place::Bag(_)) && item.id == id;
        bag.items().find(is_there).unwrap().0
    };
    game.press(KeyCode::KeyI);
    let bow = game.slot(place_of(ItemId::Bow));
    game.click(bow, MouseButton::Left);
    game.steps(3);
    assert!(!is_seen(&mut game, "Usa"), "nobody drinks a bow");

    let elixir = game.slot(place_of(ItemId::FameElixir));
    game.click(elixir, MouseButton::Left);
    game.steps(3);
    assert!(is_seen(&mut game, "Consumabile"));
    assert!(game.shows("Fama guadagnata +50%") && game.shows("Dura 60 min"));
    click_word(&mut game, "Usa");
    game.steps(3);
    assert_eq!(game.inventory(player).count(ItemId::FameElixir), 1);
    assert_eq!(game.get::<Statuses>(player).fame_multiplier(), 1.5);

    // With the last one its card goes away.
    click_word(&mut game, "Usa");
    game.steps(3);
    assert_eq!(game.inventory(player).count(ItemId::FameElixir), 0);
    assert!(!is_seen(&mut game, "Usa"));
}

#[test]
fn what_is_earned_rises_from_the_head() {
    fn seen(game: &mut Game, text: &str) -> Option<Vec2> {
        let world = game.app.world_mut();
        world
            .query::<(&Text2d, &Transform, Has<ChildOf>)>()
            .iter(world)
            .find(|(shown, _, is_shadow)| shown.0 == text && !is_shadow)
            .map(|(_, transform, _)| transform.translation.xy())
    }
    fn count(game: &mut Game) -> usize {
        let world = game.app.world_mut();
        world
            .query::<&Text2d>()
            .iter(world)
            .filter(|shown| shown.0.starts_with('+'))
            .count()
    }

    let mut game = start_playing();
    let player = game.player();
    // Not with the numbers of the damage.
    game.resource_mut::<Settings>().shows_numbers = false;
    game.seconds(0.5);
    assert_eq!(count(&mut game), 0, "what one starts with is no news");

    game.set(player, Fame(300_000));
    game.set(player, Gold(START_GOLD + 70));
    game.steps(3);
    let fame = seen(&mut game, "+300.000").expect("the fame");
    let gold = seen(&mut game, "+70").expect("the gold");
    assert!(fame.y > gold.y + 8.0, "one over the other");
    let head = game.resource::<Map>().to_screen(START);
    assert!((fame.x - head.x).abs() < 40.0 && gold.y > head.y + 40.0);

    // What comes at once is added to the same text.
    game.set(player, Gold(START_GOLD + 100));
    game.steps(3);
    assert!(seen(&mut game, "+70").is_none() && seen(&mut game, "+100").is_some());
    game.seconds(0.4);
    assert!(seen(&mut game, "+300.000").unwrap().y > fame.y + 8.0);
    game.seconds(1.5);
    assert_eq!(count(&mut game), 0);

    // Spending is not earning.
    game.set(player, Gold(5));
    game.steps(3);
    assert_eq!(count(&mut game), 0);
}

mod combat_hud {
    use super::*;
    use drago_client::{
        combat::{crowd::Focused, definition::Dose, spells::StatusId, stats::Stat},
        render::{
            atlas::{Frame, spell_icon, status_icon},
            frames,
        },
        ui::{GREEN, RED, stats::StatsWindow},
    };

    fn image(game: &mut Game, frame: &Frame, size: f32) -> Entity {
        let world = game.app.world_mut();
        world
            .query::<(Entity, &ImageNode, &Node, &InheritedVisibility)>()
            .iter(world)
            .find(|(_, image, node, visible)| {
                visible.get() && image.rect == Some(frame.rect()) && node.width == px(size)
            })
            .unwrap_or_else(|| panic!("missing picture {frame:?}"))
            .0
    }

    fn icon(game: &mut Game, status: StatusId) -> Entity {
        image(game, status_icon(status), 22.0)
    }

    #[test]
    fn rows_wrap_and_hover_tracks_the_actual_dose() {
        let mut game = start_playing();
        let (me, dragon) = (game.player(), game.dragon());
        game.place(me, ARENA.center + Vec2::X * 8.0);
        let enemy = game.dummy(ActorKind::Goblin, ARENA.center + Vec2::X * 6.0);
        game.resource_mut::<Selection>().0 = Some(enemy);
        game.apply(me, StatusId::Hasted.def());
        game.apply(dragon, StatusId::Exposed.def());
        for buff in [
            StatusId::Furious,
            StatusId::Warded,
            StatusId::Thorny,
            StatusId::Nimble,
            StatusId::Enraged,
            StatusId::Hardened,
            StatusId::Bloodthirsty,
            StatusId::Explosive,
        ] {
            game.apply(enemy, buff.def());
        }
        let dose = Dose::new(StatusId::Burning.def()).dealing(11.0);
        game.give(enemy, me, dose, 1);
        game.steps(4);
        assert!(game.shows("60 / 60"));
        let own = icon(&mut game, StatusId::Hasted);
        let burn = icon(&mut game, StatusId::Burning);
        let buff = icon(&mut game, StatusId::Furious);
        let ninth = icon(&mut game, StatusId::Explosive);
        let boss = icon(&mut game, StatusId::Exposed);
        let first = area(&game, burn);
        assert!(area(&game, own).max.x < first.min.x);
        assert!(first.max.x < area(&game, buff).min.x);
        assert!(area(&game, ninth).min.y > first.max.y);
        assert_eq!(area(&game, ninth).min.x, first.min.x);
        assert!(area(&game, boss).min.x > 420.0);
        assert_eq!(game.get::<BorderColor>(burn), BorderColor::all(RED));
        assert_eq!(game.get::<BorderColor>(buff), BorderColor::all(GREEN));

        game.point(first.center());
        assert!(game.shows("11 danni magici al secondo"));
        game.give(enemy, me, dose, 2);
        game.steps(2);
        assert_eq!(icon(&mut game, StatusId::Burning), burn);
        assert!(game.shows("22 danni magici al secondo"));
        assert!(game.shows("Livello 2") && game.shows("Si può purificare"));
        game.set(enemy, Statuses::default());
        game.steps(2);
        assert!(!game.shows("22 danni magici al secondo"));
        assert!(!game.has::<ImageNode>(burn));
    }

    #[test]
    fn shields_focus_and_control_memory() {
        let mut game = start_playing();
        let me = game.player();
        game.apply(me, StatusId::Warded.def());
        let other = game.dummy(ActorKind::Player, START + Vec2::X);
        game.resource_mut::<Selection>().0 = Some(other);
        game.set(other, Focused(4));
        game.apply(other, StatusId::Rooted.def());
        game.steps(4);
        let focus = image(&mut game, &frames::FOCUS_ICON[0][0], 22.0);
        let resist = image(&mut game, &frames::RESIST_ICON[0][1], 22.0);
        let grey = game.get::<BorderColor>(resist);
        assert_eq!(grey, game.get::<BorderColor>(focus));
        assert_ne!(grey, BorderColor::all(GREEN));
        assert_ne!(grey, BorderColor::all(RED));
        game.point(area(&game, focus).center());
        assert!(game.shows("Focus Fire") && game.shows("Danni subiti -10%"));
        game.point(area(&game, resist).center());
        assert!(game.shows("Resistenza: radici"));
        let world = game.app.world_mut();
        let white = world
            .query::<(&BackgroundColor, &Node, &InheritedVisibility)>()
            .iter(world)
            .filter(|(color, node, visible)| {
                visible.get()
                    && color.0 == Color::WHITE
                    && matches!(node.width, Val::Percent(width) if (8.0..9.0).contains(&width))
            })
            .count();
        assert_eq!(white, 2, "one shield on the badge and one on the HUD");
    }

    #[test]
    fn roots_only_block_movement_but_silence_blocks_both() {
        let mut game = start_playing();
        let me = game.player();
        let mut inventory = game.get::<Inventory>(me);
        inventory.choose_spell(Place::Equipped(Slot::Shoes), SpellId::Dodge);
        game.set(me, inventory);
        game.apply(me, StatusId::Rooted.def());
        game.steps(3);
        let dodge = image(&mut game, spell_icon(SpellId::Dodge), 54.0);
        let thrust = image(&mut game, spell_icon(SpellId::Thrust), 54.0);
        assert_ne!(game.get::<ImageNode>(dodge).color, Color::WHITE);
        assert_eq!(game.get::<ImageNode>(thrust).color, Color::WHITE);
        let reason = image(&mut game, status_icon(StatusId::Rooted), 24.0);
        assert!(area(&game, dodge).contains(area(&game, reason).center()));
        for status in [StatusId::Silenced, StatusId::Stunned] {
            game.apply(me, status.def());
            game.steps(2);
            assert_ne!(game.get::<ImageNode>(thrust).color, Color::WHITE);
            assert_ne!(game.get::<ImageNode>(dodge).color, Color::WHITE);
            image(&mut game, status_icon(status), 24.0);
        }
    }

    #[test]
    fn statistics_explain_equipment_before_effects() {
        let mut game = start_playing();
        let me = game.player();
        game.press(KeyCode::KeyI);
        game.resource_mut::<StatsWindow>().is_open = true;
        game.apply(me, StatusId::Furious.def());
        game.apply(me, StatusId::Weakened.def());
        game.steps(3);
        for stat in Stat::ALL {
            assert!(game.shows(&format!("{}:", stat.name())));
        }
        assert!(game.shows("Base 100%") && game.shows("Elmo di cuoio T1 +5%"));
        assert!(game.shows("Giacca di cuoio T1 +10%"));
        assert!(game.shows("Effetti +35% (Lama furiosa +50%, Indebolito -15%)"));
        assert!(game.shows("Danni: 155%"));
        game.set(me, Statuses::default());
        game.steps(2);
        assert!(game.shows("Danni: 115%"));
        let mut inventory = game.get::<Inventory>(me);
        assert!(inventory.add(drago_client::items::inventory::Item::new(
            ItemId::LeatherHelmet2,
        )));
        assert!(inventory.swap(Place::Bag(2), Place::Equipped(Slot::Helmet), None));
        game.set(me, inventory);
        game.steps(3);
        assert!(game.shows("Elmo di cuoio T2 +8%"));
        assert!(game.shows("Danni: 118%"));
        game.press(KeyCode::Escape);
        assert!(!game.resource::<StatsWindow>().is_open);
        assert!(game.resource::<InventoryWindow>().is_open);
        assert!(!game.resource::<SettingsWindow>().is_open);
    }
}
