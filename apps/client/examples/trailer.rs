//! Plays the game with a simulated mouse and keyboard and records a video of
//! it. No window is opened, and time advances in equal steps: the video is
//! smooth even on a slow computer. Needs `ffmpeg`.
//!
//! `cargo run --features dev --example trailer -- [video.mp4] [scene...]`

use std::{
    collections::BTreeMap,
    f32::consts::TAU,
    io::Write,
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::{Arc, Mutex},
    time::Duration,
};

use bevy::{
    app::PluginsState,
    asset::RenderAssetUsages,
    audio::AudioPlugin,
    camera::{NormalizedRenderTarget, RenderTarget},
    input::{
        ButtonState,
        keyboard::{Key, KeyboardInput},
        mouse::MouseButtonInput,
    },
    picking::pointer::{Location, PointerAction, PointerButton, PointerId, PointerInput},
    prelude::*,
    render::{
        RenderPlugin,
        render_resource::{Extent3d, TextureDimension, TextureFormat},
        view::screenshot::{Screenshot, ScreenshotCaptured},
    },
    tasks::tick_global_task_pools_on_main_thread,
    time::TimeUpdateStrategy,
    ui::UiGlobalTransform,
    window::{ExitCondition, PrimaryWindow, WindowResolution},
    winit::WinitPlugin,
};
use drago_client::{
    ClientPlugin, RulesPlugin,
    actors::{
        ActorKind, Faction, Mover, Player, Position,
        dragon::{Dragon, DragonPhase, DragonState},
    },
    combat::{
        cast::{Casting, Cooldowns},
        damage::{Dead, Health},
        mana::Mana,
        spells::SpellId,
        status::Statuses,
    },
    config::{MAP_SEED, SCALES},
    items::{
        catalog::{ItemId, Slot},
        chest::{AtChest, Chest},
        inventory::{Inventory, Item, Place, SpellKey},
    },
    render::{atlas::Atlas, scene::lens::Lens},
    settings::{CastMode, Settings},
    state::AppState,
    ui::{GOLD, INK, TEXT, inventory::ItemSlot, label},
    world::{
        generate::generate,
        grid::{Map, Prop, tile_of},
    },
};

const SIZE: UVec2 = UVec2::new(1920, 1080);
const FPS: u32 = 60;
/// Length of each half of a cut, through black.
const FADE: f32 = 0.35;

type Scene = (&'static str, fn(&mut Film));

/// Each scene prepares what it needs, so that any of them can be recorded alone.
const SCENES: &[Scene] = &[
    ("menu", menu),
    ("meadow", meadow),
    ("forest", forest),
    ("rocks", rocks),
    ("dragon", dragon),
    ("rage", rage),
    ("finale", finale),
];

fn main() {
    let mut arguments = std::env::args().skip(1);
    let video = PathBuf::from(
        arguments
            .next()
            .unwrap_or_else(|| "target/trailer.mp4".into()),
    );
    let wanted: Vec<String> = arguments.collect();

    let mut film = Film::new(&video);
    film.wait_for_files();
    for (name, scene) in SCENES {
        if wanted.is_empty() || wanted.iter().any(|wanted| wanted == name) {
            if *name != "menu" {
                film.enter_world();
            }
            let start = film.frames;
            scene(&mut film);
            println!(
                "{name}: from {:.1} s to {:.1} s",
                film.seconds(start),
                film.seconds(film.frames)
            );
        }
    }
    film.finish();
    println!("{}", video.display());
}

// Scenes

fn menu(film: &mut Film) {
    film.hand = Vec2::new(1500.0, 820.0);
    film.fade_in();
    film.wait(1.6);
    let play = film.text("Play");
    film.glide(Spot::Pixel(play), 0.8);
    film.wait(0.3);
    film.click(MouseButton::Left);
    film.wait(1.2);
    let start = film.map().start;
    film.walk(start + Vec2::new(8.0, 0.0), 2.6);
    film.fade_out();
}

fn meadow(film: &mut Film) {
    film.go_to_camp(ActorKind::Goblin, 9.5);
    film.equip(ItemId::RunicSabre);
    film.fade_in();
    film.approach(4.5, 3.0);
    // The preview stays on the screen for a moment, to be seen.
    film.cast(SpellKey::Q);
    film.glide_to_enemy(0.7);
    film.wait(0.2);
    film.click(MouseButton::Left);
    film.wait(0.5);
    film.approach(1.8, 1.5);
    film.aim_at_enemy(SpellKey::W, 0.3);
    film.wait(0.7);
    film.approach(1.5, 1.0);
    film.cast(SpellKey::E);
    film.wait(0.8);
    film.fight(&[SpellKey::W, SpellKey::Q], 1.8, 5.6);
    film.wait(0.9);
    film.fade_out();
}

fn forest(film: &mut Film) {
    film.go_to_camp(ActorKind::Archer, 9.5);
    film.equip(ItemId::RunicLongbow);
    film.choose(Slot::Weapon, SpellId::RunicFan);
    film.fade_in();
    film.approach(6.5, 2.0);
    film.aim_at_enemy(SpellKey::W, 0.6);
    film.wait(1.0);
    film.aim_at_enemy(SpellKey::E, 0.4);
    film.wait(1.0);
    film.fight(&[SpellKey::W, SpellKey::Q], 6.0, 5.0);
    film.wait(0.9);
    film.fade_out();
}

fn rocks(film: &mut Film) {
    film.go_to_camp(ActorKind::Shaman, 8.5);
    film.equip(ItemId::RunicRod);
    film.choose(Slot::Weapon, SpellId::RunicCircle);
    film.choose(Slot::Helmet, SpellId::Purification);
    // Some health to give back, for the healing to be seen.
    film.set_health::<Player>(0.3);
    film.fade_in();
    film.approach(5.0, 2.0);
    film.aim_at_enemy(SpellKey::Q, 0.5);
    film.wait(1.3);
    // Their curse goes away with the helmet's spell.
    film.wait_until(2.0, |film| film.is_cursed());
    film.wait(0.5);
    film.cast(SpellKey::R);
    film.wait(1.1);
    film.cast(SpellKey::W);
    film.glide(Spot::Player, 0.4);
    film.click(MouseButton::Left);
    film.wait(1.0);
    film.fight(&[SpellKey::Q], 5.5, 3.5);
    film.cast(SpellKey::E);
    film.wait(2.3);
    film.fade_out();
}

fn dragon(film: &mut Film) {
    let arena = film.map().arena;
    film.place_player(arena.center - Vec2::new(arena.radius + 2.5, 0.0));
    film.equip(ItemId::RunicSabre);
    film.fade_in();
    film.walk(arena.center - Vec2::new(8.0, 0.0), 3.5);
    // It breathes fire as soon as it sees the player, who steps aside.
    film.wait_until(4.0, |film| film.dragon_casts() == Some(SpellId::FireBreath));
    film.wait(0.25);
    film.walk(arena.center + Vec2::new(-4.5, 7.0), 2.6);
    film.approach(2.6, 2.5);
    film.aim_at_enemy(SpellKey::W, 0.3);
    film.wait(0.6);
    film.cast(SpellKey::E);
    film.wait(0.6);
    film.fight(&[SpellKey::Q], 2.6, 3.9);
    film.fade_out();
}

fn rage(film: &mut Film) {
    let center = film.map().arena.center;
    film.place_player(center + Vec2::new(-6.5, 4.0));
    film.equip(ItemId::RunicSabre);
    // The end of a fight that lasts two minutes or more.
    film.set_health::<Dragon>(0.08);
    film.fade_in();
    film.wait_until(4.0, |film| film.dragon_casts() == Some(SpellId::MeteorRain));
    film.wait(0.8);
    film.walk(center + Vec2::new(1.0, 7.5), 2.2);
    film.approach(2.6, 2.5);
    film.cast(SpellKey::E);
    film.wait(0.6);
    film.fight(&[SpellKey::Q], 2.6, 1.7);
    film.aim_at_enemy(SpellKey::W, 0.3);
    film.wait(0.6);
    // The next blow is the last one.
    if film.dragon_phase() == DragonPhase::Alive {
        film.set_health::<Dragon>(0.001);
    }
    film.fight(&[SpellKey::Q], 2.6, 5.0);
    film.wait(2.2);

    let chest = film.map().arena.chest;
    film.walk(chest - Vec2::new(4.5, -1.0), 4.0);
    film.glide(Spot::Above(chest, 14.0), 0.6);
    film.click(MouseButton::Left);
    film.wait_until(4.0, |film| {
        let player = film.player();
        film.app.world().entity(player).contains::<AtChest>()
    });
    film.wait(0.8);
    let scales = film.slot(Place::Chest(0));
    film.glide(Spot::Pixel(scales), 0.6);
    film.click(MouseButton::Left);
    film.wait(1.5);
    // The card of the scales has moved the chest aside.
    let scales = film.slot(Place::Chest(0));
    film.glide(Spot::Pixel(scales), 0.4);
    let free = film.inventory().first_free().expect("room in the bag");
    let bag = film.slot(free);
    film.drag(scales, bag, 0.9);
    let taken = film.inventory().count(ItemId::DragonScale);
    assert_eq!(taken, u32::from(SCALES), "the scales are in the bag");
    film.wait(1.2);
    film.press(KeyCode::Escape);
    film.wait(0.6);
    film.fade_out();
}

fn finale(film: &mut Film) {
    let center = film.map().arena.center;
    film.equip(ItemId::RunicRod);
    film.place_player(center + Vec2::new(-5.5, 2.5));
    // The minute of waiting is not in the video: only its last seconds.
    if film.dragon_phase() == DragonPhase::Alive {
        film.set_health::<Dragon>(0.0);
        film.hidden(2.0);
    }
    film.app
        .world_mut()
        .resource_mut::<DragonState>()
        .since_death = 57.6;
    film.hand = Vec2::new(1250.0, 560.0);
    film.fade_in();
    film.wait_until(4.0, |film| film.dragon_phase() == DragonPhase::Alive);
    film.wait(0.5);
    // The largest spell of the rod.
    film.aim_at_enemy(SpellKey::E, 0.7);
    film.wait(3.4);
    film.fade_out();
    film.title();
}

/// Where the mouse goes.
#[derive(Clone, Copy)]
enum Spot {
    Pixel(Vec2),
    Ground(Vec2),
    /// Pixels of the art above a point of the ground.
    Above(Vec2, f32),
    Unit(Entity),
    Player,
}

struct Film {
    app: App,
    canvas: Handle<Image>,
    recorder: Arc<Mutex<Recorder>>,
    frames: u32,
    /// Position of the mouse, in pixels.
    hand: Vec2,
    last_hand: Vec2,
    pointer: Entity,
    veil: Entity,
}

impl Film {
    fn new(video: &PathBuf) -> Self {
        // Never shown: the game only reads its size.
        let window = Window {
            resolution: WindowResolution::new(SIZE.x, SIZE.y),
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
                .set(ImagePlugin::default_nearest())
                .set(RenderPlugin {
                    // Otherwise things appear only after their shader is ready.
                    synchronous_pipeline_compilation: true,
                    ..default()
                })
                .disable::<AudioPlugin>()
                .disable::<WinitPlugin>(),
            RulesPlugin {
                map: generate(MAP_SEED),
                luck: 1,
            },
            ClientPlugin,
        ))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
            1.0 / f64::from(FPS),
        )));
        while app.plugins_state() == PluginsState::Adding {
            tick_global_task_pools_on_main_thread();
        }
        app.finish();
        app.cleanup();
        app.update();

        let world = app.world_mut();
        // The previews stay on the screen until the click, to be seen.
        world.resource_mut::<Settings>().cast_mode = CastMode::Confirm;
        let mut images = world.resource_mut::<Assets<Image>>();
        let canvas = images.add(Image::new_target_texture(
            SIZE.x,
            SIZE.y,
            TextureFormat::Rgba8UnormSrgb,
            None,
        ));
        let arrow = images.add(arrow());
        let camera = world
            .query_filtered::<Entity, With<Camera2d>>()
            .single(world)
            .expect("the game has a camera");
        world.entity_mut(camera).insert((
            RenderTarget::Image(canvas.clone().into()),
            IsDefaultUiCamera,
        ));
        let veil = world
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: percent(100),
                    height: percent(100),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(INK),
                GlobalZIndex(1000),
                Pickable::IGNORE,
            ))
            .id();
        let pointer = world
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    ..default()
                },
                ImageNode::new(arrow),
                GlobalZIndex(999),
                Pickable::IGNORE,
            ))
            .id();
        Self {
            app,
            canvas,
            recorder: Arc::new(Mutex::new(Recorder::new(video))),
            frames: 0,
            hand: SIZE.as_vec2() / 2.0,
            last_hand: SIZE.as_vec2() / 2.0,
            pointer,
            veil,
        }
    }

    /// Images and fonts are read in the background.
    fn wait_for_files(&mut self) {
        for _ in 0..100 {
            self.step();
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// Skips the menu, when its scene is not recorded.
    fn enter_world(&mut self) {
        let world = self.app.world_mut();
        if *world.resource::<State<AppState>>().get() == AppState::Menu {
            world
                .resource_mut::<NextState<AppState>>()
                .set(AppState::Playing);
            self.hidden(1.0);
        }
    }

    // Time

    fn seconds(&self, frames: u32) -> f32 {
        frames as f32 / FPS as f32
    }

    /// One step of the game, with the mouse in its place.
    fn step(&mut self) {
        let hand = self.hand;
        let world = self.app.world_mut();
        world
            .query_filtered::<&mut Window, With<PrimaryWindow>>()
            .single_mut(world)
            .expect("the game has a window")
            .set_cursor_position(Some(hand));
        let scale = world.resource::<UiScale>().0;
        let mut node = world
            .get_mut::<Node>(self.pointer)
            .expect("the pointer is there");
        node.left = px(hand.x / scale);
        node.top = px(hand.y / scale);
        // Three screen pixels for each pixel of the drawing, like the rest.
        node.width = px(ARROW_SIZE.x as f32 * 3.0 / scale);
        node.height = px(ARROW_SIZE.y as f32 * 3.0 / scale);
        let delta = hand - self.last_hand;
        self.last_hand = hand;
        self.send_pointer(PointerAction::Move { delta });
        self.app.update();
    }

    /// One frame of the video.
    fn frame(&mut self) {
        let recorder = self.recorder.clone();
        let number = self.frames;
        self.frames += 1;
        self.app
            .world_mut()
            .spawn(Screenshot::image(self.canvas.clone()))
            .observe(move |shot: On<ScreenshotCaptured>| {
                let pixels = shot.image.data.as_deref().expect("the frame has pixels");
                recorder
                    .lock()
                    .expect("the recorder works")
                    .add(number, pixels);
            });
        self.step();
    }

    fn wait(&mut self, seconds: f32) {
        for _ in 0..(seconds * FPS as f32).round() as u32 {
            self.frame();
        }
    }

    /// Time that passes in the game but not in the video.
    fn hidden(&mut self, seconds: f32) {
        for _ in 0..(seconds * FPS as f32).round() as u32 {
            self.step();
        }
    }

    fn wait_until(&mut self, limit: f32, is_done: impl Fn(&mut Self) -> bool) {
        for _ in 0..(limit * FPS as f32) as u32 {
            if is_done(self) {
                return;
            }
            self.frame();
        }
    }

    // Cuts

    fn set_veil(&mut self, alpha: f32) {
        let veil = self.veil;
        self.app
            .world_mut()
            .entity_mut(veil)
            .insert(BackgroundColor(INK.with_alpha(alpha)));
    }

    fn fade(&mut self, from: f32, to: f32) {
        let count = (FADE * FPS as f32) as u32;
        for step in 1..=count {
            self.set_veil(from.lerp(to, step as f32 / count as f32));
            self.frame();
        }
    }

    fn fade_in(&mut self) {
        // The map around the new place appears before the picture does.
        self.hidden(0.1);
        self.fade(1.0, 0.0);
    }

    fn fade_out(&mut self) {
        self.fade(0.0, 1.0);
        // Everybody starts the next scene in good health.
        self.set_health::<Player>(1.0);
        let player = self.player();
        let mut player = self.app.world_mut().entity_mut(player);
        player.insert(Cooldowns::of_keys());
        player.insert(Statuses::default());
        let mut mana = player.get_mut::<Mana>().expect("the player has mana");
        mana.current = mana.max;
    }

    fn title(&mut self) {
        self.hand = Vec2::splat(-100.0);
        let veil = self.veil;
        let world = self.app.world_mut();
        world.resource_scope(|world, atlas: Mut<Atlas>| {
            world.entity_mut(veil).with_children(|screen| {
                screen.spawn(label(&atlas, "DRAGO DI CENERE", 104.0, GOLD));
                screen.spawn(label(&atlas, "La cassa di Vharok ti aspetta", 30.0, TEXT));
            });
        });
        self.wait(2.8);
    }

    // Mouse and keyboard

    /// Tells the interface, which looks for the mouse where the camera draws.
    fn send_pointer(&mut self, action: PointerAction) {
        let location = Location {
            target: NormalizedRenderTarget::Image(self.canvas.clone().into()),
            position: self.hand,
        };
        self.app
            .world_mut()
            .write_message(PointerInput::new(PointerId::Mouse, location, action));
    }

    fn window(&mut self) -> Entity {
        let world = self.app.world_mut();
        world
            .query_filtered::<Entity, With<PrimaryWindow>>()
            .single(world)
            .expect("the game has a window")
    }

    fn button(&mut self, button: MouseButton, state: ButtonState) {
        let window = self.window();
        self.app.world_mut().write_message(MouseButtonInput {
            button,
            state,
            window,
        });
        let button = match button {
            MouseButton::Right => PointerButton::Secondary,
            _ => PointerButton::Primary,
        };
        self.send_pointer(match state {
            ButtonState::Pressed => PointerAction::Press(button),
            ButtonState::Released => PointerAction::Release(button),
        });
    }

    fn click(&mut self, button: MouseButton) {
        self.button(button, ButtonState::Pressed);
        self.wait(0.05);
        self.button(button, ButtonState::Released);
        self.wait(0.05);
    }

    fn press(&mut self, key: KeyCode) {
        let window = self.window();
        for state in [ButtonState::Pressed, ButtonState::Released] {
            self.app.world_mut().write_message(KeyboardInput {
                key_code: key,
                logical_key: Key::Dead(None),
                state,
                text: None,
                repeat: false,
                window,
            });
            self.wait(0.04);
        }
    }

    /// Pixel of a place. Places out of the picture are brought back to its edge.
    fn pixel(&mut self, spot: Spot) -> Vec2 {
        let (ground, lift) = match spot {
            Spot::Pixel(pixel) => return pixel,
            Spot::Ground(ground) => (ground, 0.0),
            Spot::Above(ground, lift) => (ground, lift),
            Spot::Player => (self.player_position(), 16.0),
            Spot::Unit(unit) => {
                let world = self.app.world();
                let Some(position) = world.get::<Position>(unit) else {
                    return self.hand;
                };
                let is_dragon = world.get::<ActorKind>(unit) == Some(&ActorKind::Dragon);
                (position.0, if is_dragon { 40.0 } else { 16.0 })
            }
        };
        let world = self.app.world_mut();
        let lens = world.resource::<Lens>();
        let at = lens.label(world.resource::<Map>(), ground, Vec2::new(0.0, lift));
        let (camera, transform) = world
            .query_filtered::<(&Camera, &Transform), With<Camera2d>>()
            .single(world)
            .expect("the game has a camera");
        camera
            .world_to_viewport(&GlobalTransform::from(*transform), at.extend(0.0))
            .unwrap_or(self.hand)
            .clamp(Vec2::splat(60.0), SIZE.as_vec2() - Vec2::new(60.0, 190.0))
    }

    /// Moves the mouse as a hand does: it starts and ends slowly.
    fn glide(&mut self, spot: Spot, seconds: f32) {
        let from = self.hand;
        let count = (seconds * FPS as f32).round().max(1.0) as u32;
        for step in 1..=count {
            let part = step as f32 / count as f32;
            // The spot can move in the meantime.
            let to = self.pixel(spot);
            self.hand = from.lerp(to, part * part * (3.0 - 2.0 * part));
            self.frame();
        }
    }

    fn drag(&mut self, from: Vec2, to: Vec2, seconds: f32) {
        self.glide(Spot::Pixel(from), 0.2);
        self.button(MouseButton::Left, ButtonState::Pressed);
        self.wait(0.15);
        self.glide(Spot::Pixel(to), seconds);
        self.wait(0.15);
        self.button(MouseButton::Left, ButtonState::Released);
        self.wait(0.1);
    }

    /// Walks towards a place with the right button held down.
    fn walk(&mut self, goal: Vec2, limit: f32) {
        self.walk_to(limit, |film| {
            (film.player_position().distance(goal) > 0.5).then_some(goal)
        });
    }

    /// Walks until the nearest enemy is this close.
    fn approach(&mut self, distance: f32, limit: f32) {
        self.walk_to(limit, |film| {
            let (_, enemy) = film.enemy()?;
            (film.player_position().distance(enemy) > distance).then_some(enemy)
        });
    }

    fn walk_to(&mut self, limit: f32, goal: impl Fn(&mut Self) -> Option<Vec2>) {
        let Some(first) = goal(self) else {
            return;
        };
        let ahead = |film: &mut Self, goal: Vec2| {
            let here = film.player_position();
            Spot::Ground(here + (goal - here).clamp_length_max(6.0))
        };
        let spot = ahead(self, first);
        self.glide(spot, 0.25);
        self.button(MouseButton::Right, ButtonState::Pressed);
        for _ in 0..(limit * FPS as f32) as u32 {
            let Some(goal) = goal(self) else {
                break;
            };
            let spot = ahead(self, goal);
            let to = self.pixel(spot);
            self.hand = self.hand.lerp(to, 0.12);
            self.frame();
        }
        self.button(MouseButton::Right, ButtonState::Released);
        self.frame();
    }

    fn glide_to_enemy(&mut self, seconds: f32) {
        if let Some((enemy, _)) = self.enemy() {
            self.glide(Spot::Unit(enemy), seconds);
        }
    }

    /// Presses the key of a spell as soon as the player can cast it.
    fn cast(&mut self, key: SpellKey) {
        self.wait_until(1.5, |film| film.can_cast(key));
        self.press(match key {
            SpellKey::Q => KeyCode::KeyQ,
            SpellKey::W => KeyCode::KeyW,
            SpellKey::E => KeyCode::KeyE,
            SpellKey::R => KeyCode::KeyR,
            SpellKey::D => KeyCode::KeyD,
            SpellKey::F => KeyCode::KeyF,
        });
    }

    /// Key, aim and click.
    fn aim_at_enemy(&mut self, key: SpellKey, seconds: f32) {
        self.cast(key);
        self.glide_to_enemy(seconds);
        self.click(MouseButton::Left);
    }

    /// Casts whatever is ready, the first keys above all, until there is
    /// nobody left nearby.
    fn fight(&mut self, keys: &[SpellKey], distance: f32, limit: f32) {
        let end = self.frames + (limit * FPS as f32) as u32;
        while self.frames < end {
            let here = self.player_position();
            if self.enemy().is_none_or(|(_, at)| at.distance(here) > 8.0) {
                return;
            }
            self.approach(distance, 0.8);
            match keys.iter().find(|key| self.can_cast(**key)) {
                Some(key) => {
                    self.aim_at_enemy(*key, 0.2);
                    self.wait(0.45);
                }
                None => self.frame(),
            }
        }
    }

    // What there is on the screen

    fn text(&mut self, text: &str) -> Vec2 {
        let world = self.app.world_mut();
        world
            .query::<(&Text, &UiGlobalTransform)>()
            .iter(world)
            .find(|(shown, _)| shown.contains(text))
            .unwrap_or_else(|| panic!("\"{text}\" is on the screen"))
            .1
            .translation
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

    fn map(&self) -> &Map {
        self.app.world().resource::<Map>()
    }

    fn player(&mut self) -> Entity {
        let world = self.app.world_mut();
        world
            .query_filtered::<Entity, With<Player>>()
            .single(world)
            .expect("the player exists")
    }

    fn player_position(&mut self) -> Vec2 {
        let player = self.player();
        self.app
            .world()
            .get::<Position>(player)
            .expect("the player is somewhere")
            .0
    }

    /// The nearest one alive.
    fn enemy(&mut self) -> Option<(Entity, Vec2)> {
        let here = self.player_position();
        let world = self.app.world_mut();
        world
            .query_filtered::<(Entity, &Position, &Faction), Without<Dead>>()
            .iter(world)
            .filter(|(_, position, faction)| {
                **faction == Faction::Enemies && position.0.distance(here) < 14.0
            })
            .map(|(entity, position, _)| (entity, position.0))
            .min_by(|a, b| a.1.distance(here).total_cmp(&b.1.distance(here)))
    }

    fn dragon_phase(&self) -> DragonPhase {
        self.app.world().resource::<DragonState>().phase
    }

    fn dragon_casts(&mut self) -> Option<SpellId> {
        let world = self.app.world_mut();
        world
            .query_filtered::<&Casting, With<Dragon>>()
            .single(world)
            .ok()
            .map(|casting| casting.spell)
    }

    fn inventory(&mut self) -> &Inventory {
        let player = self.player();
        self.app
            .world()
            .get::<Inventory>(player)
            .expect("the player has an inventory")
    }

    fn can_cast(&mut self, key: SpellKey) -> bool {
        let Some(spell) = self.inventory().spell(key, false) else {
            return false;
        };
        let player = self.player();
        let player = self.app.world().entity(player);
        !player.contains::<Casting>()
            && player
                .get::<Cooldowns>()
                .is_some_and(|cooldowns| cooldowns.is_ready(spell))
            && player
                .get::<Mana>()
                .is_some_and(|mana| mana.affords(spell.def()))
            && player
                .get::<Statuses>()
                .is_some_and(|statuses| !statuses.is_stunned())
    }

    fn is_cursed(&mut self) -> bool {
        let player = self.player();
        self.app
            .world()
            .get::<Statuses>(player)
            .is_some_and(|statuses| statuses.iter().any(|status| status.def.is_debuff))
    }

    // Preparation of the scenes

    fn place_player(&mut self, position: Vec2) {
        let player = self.player();
        self.app
            .world_mut()
            .entity_mut(player)
            .insert((Position(position), Mover::default()));
    }

    /// Health as a part of the maximum.
    fn set_health<T: Component>(&mut self, part: f32) {
        let world = self.app.world_mut();
        let mut query = world.query_filtered::<&mut Health, With<T>>();
        for mut health in query.iter_mut(world) {
            health.current = health.max * part;
        }
    }

    /// Near a camp of this kind only, far from the others, where trees and
    /// rocks hide the least.
    fn go_to_camp(&mut self, kind: ActorKind, distance: f32) {
        let map = self.map();
        // Tall things around a point, those in front of it above all.
        let hidden = |at: Vec2| -> f32 {
            let around = -7..=7;
            around
                .clone()
                .flat_map(|y| around.clone().map(move |x| Vec2::new(x as f32, y as f32)))
                .filter(|offset| {
                    map.tile_at(at + *offset)
                        .is_none_or(|tile| tile.prop().is_some_and(Prop::is_tall))
                })
                .map(|offset| {
                    let near = 1.0 / (1.0 + offset.length() / 3.0);
                    let is_in_front = offset.x + offset.y > -0.5;
                    near * if is_in_front { 2.5 } else { 1.0 }
                })
                .sum()
        };
        let (place, _) = map
            .camps
            .iter()
            .filter(|camp| {
                camp.members.len() > 1 && camp.members.iter().all(|member| *member == kind)
            })
            .flat_map(|camp| {
                (0..12).map(move |step| {
                    let side = Vec2::from_angle(step as f32 * TAU / 12.0);
                    (camp.position, camp.position + side * distance)
                })
            })
            .filter(|(camp, spot)| {
                let is_alone = map.camps.iter().all(|other| {
                    other.position == *camp
                        || other
                            .position
                            .distance(*spot)
                            .min(other.position.distance(*camp))
                            > 13.0
                });
                is_alone && map.is_walkable(tile_of(*spot))
            })
            .map(|(camp, spot)| {
                let middle = camp.lerp(spot, 0.4);
                (spot, hidden(middle) + hidden(camp) + hidden(spot) * 0.5)
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .expect("a camp of this kind");
        self.place_player(place);
    }

    fn equip(&mut self, id: ItemId) {
        let player = self.player();
        let mut inventory = self
            .app
            .world_mut()
            .get_mut::<Inventory>(player)
            .expect("the player has an inventory");
        if inventory.weapon() == Some(id) {
            return;
        }
        let find = |inventory: &Inventory| {
            (0..24).map(Place::Bag).find(|place| {
                inventory
                    .get(*place, &Chest::default())
                    .is_some_and(|item| item.id == id)
            })
        };
        if find(&inventory).is_none() {
            inventory.add(Item::new(id));
        }
        let place = find(&inventory).expect("there is room in the bag");
        inventory.swap(place, Place::Equipped(Slot::Weapon), None);
    }

    /// Chooses a spell of something the player wears.
    fn choose(&mut self, slot: Slot, spell: SpellId) {
        let player = self.player();
        self.app
            .world_mut()
            .get_mut::<Inventory>(player)
            .expect("the player has an inventory")
            .choose_spell(Place::Equipped(slot), spell);
    }

    /// Waits for the last frames, which come back from the graphics card late.
    fn finish(mut self) {
        for _ in 0..200 {
            if self.recorder.lock().expect("the recorder works").next == self.frames {
                break;
            }
            self.step();
            std::thread::sleep(Duration::from_millis(5));
        }
        let mut recorder = self.recorder.lock().expect("the recorder works");
        assert_eq!(recorder.next, self.frames, "some frames are missing");
        recorder.close();
    }
}

/// Sends the frames to `ffmpeg`, in order.
struct Recorder {
    encoder: Child,
    next: u32,
    /// Frames that arrived before the one they follow.
    early: BTreeMap<u32, Vec<u8>>,
}

impl Recorder {
    fn new(video: &PathBuf) -> Self {
        if let Some(folder) = video.parent() {
            std::fs::create_dir_all(folder).expect("the folder can be created");
        }
        let encoder = Command::new("ffmpeg")
            .args(["-y", "-loglevel", "error"])
            .args(["-f", "rawvideo", "-pixel_format", "rgba"])
            .args(["-video_size", &format!("{}x{}", SIZE.x, SIZE.y)])
            .args(["-framerate", &FPS.to_string(), "-i", "-"])
            .args(["-vf", "scale=out_color_matrix=bt709:out_range=tv"])
            .args(["-c:v", "libx264", "-preset", "veryfast", "-crf", "16"])
            .args(["-pix_fmt", "yuv420p", "-movflags", "+faststart"])
            .args(["-color_primaries", "bt709", "-color_trc", "bt709"])
            .args(["-colorspace", "bt709", "-color_range", "tv"])
            .arg(video)
            .stdin(Stdio::piped())
            .spawn()
            .expect("ffmpeg is installed");
        Self {
            encoder,
            next: 0,
            early: BTreeMap::new(),
        }
    }

    fn add(&mut self, number: u32, pixels: &[u8]) {
        assert_eq!(pixels.len(), (SIZE.x * SIZE.y * 4) as usize);
        self.early.insert(number, pixels.to_vec());
        while let Some(pixels) = self.early.remove(&self.next) {
            self.encoder
                .stdin
                .as_mut()
                .expect("the video is open")
                .write_all(&pixels)
                .expect("ffmpeg takes the frame");
            self.next += 1;
        }
    }

    fn close(&mut self) {
        drop(self.encoder.stdin.take());
        let result = self.encoder.wait().expect("ffmpeg ends");
        assert!(result.success(), "ffmpeg could not write the video");
    }
}

const ARROW: [&str; 15] = [
    "#..........",
    "##.........",
    "#o#........",
    "#oo#.......",
    "#ooo#......",
    "#oooo#.....",
    "#ooooo#....",
    "#oooooo#...",
    "#ooooooo#..",
    "#oooooooo#.",
    "#ooooo#####",
    "#oo#oo#....",
    "#o#.#oo#...",
    "##..#oo#...",
    "#....##....",
];
const ARROW_SIZE: UVec2 = UVec2::new(11, 15);

/// The mouse pointer: the real one belongs to the system, not to the picture.
fn arrow() -> Image {
    let pixels = ARROW
        .iter()
        .flat_map(|row| row.bytes())
        .flat_map(|pixel| match pixel {
            b'#' => [24, 20, 37, 255],
            b'o' => [255, 246, 224, 255],
            _ => [0; 4],
        })
        .collect();
    Image::new(
        Extent3d {
            width: ARROW_SIZE.x,
            height: ARROW_SIZE.y,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}
