//! Measures frames per second and memory in the worst cases of the design: the
//! whole world crossed, then the dragon with twenty enemies, then twenty riders
//! around a tower of the island, at 1920x1080. No window is opened, so the
//! refresh rate of the screen does not hide the result.
//!
//! `cargo run --release --example benchmark`

use std::{
    process::Command,
    time::{Duration, Instant},
};

use bevy::{
    app::ScheduleRunnerPlugin,
    audio::AudioPlugin,
    camera::RenderTarget,
    prelude::*,
    render::{
        Render, RenderApp, RenderSystems,
        render_resource::{PollType, TextureFormat},
        renderer::RenderDevice,
    },
    window::{ExitCondition, WindowResolution},
    winit::WinitPlugin,
};
use drago_client::{
    ClientPlugin, RulesPlugin,
    actors::{Actor, ActorKind, Mover, Player, Position, enemies::Minion},
    combat::{
        cast::{Aim, CastRequest, Cooldowns},
        damage::Health,
        mana::Mana,
        spells::SpellId,
    },
    config::{MAP_SEED, WORLD_SIZE},
    items::catalog::ItemId,
    mounts::Riding,
    state::AppState,
    world::{
        generate::generate,
        grid::{Camp, Map},
        island::ISLAND,
    },
};

const SIZE: UVec2 = UVec2::new(1920, 1080);
/// Tiles between two stops while crossing the map.
const STRIDE: usize = 24;
/// Frames at each stop.
const STOP: usize = 3;
const WARM_UP: Duration = Duration::from_secs(3);
const MEASURE: Duration = Duration::from_secs(12);

#[derive(Resource, Default)]
struct Bench {
    frame: usize,
    /// The dragon first, then the island.
    is_above: bool,
    arrived: Option<Instant>,
    last: Option<Instant>,
    frames: Vec<f32>,
}

fn main() -> AppExit {
    let mut map = generate(MAP_SEED);
    for side in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y] {
        map.camps.push(Camp {
            position: map.arena.center + side * 5.0,
            members: vec![
                ActorKind::Goblin,
                ActorKind::Archer,
                ActorKind::Shaman,
                ActorKind::Goblin,
                ActorKind::Archer,
            ],
        });
    }
    let mut app = App::new();
    app.add_plugins((
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    resolution: WindowResolution::new(SIZE.x, SIZE.y),
                    ..default()
                }),
                exit_condition: ExitCondition::DontExit,
                ..default()
            })
            .set(ImagePlugin::default_nearest())
            .disable::<AudioPlugin>()
            .disable::<WinitPlugin>(),
        ScheduleRunnerPlugin::run_loop(Duration::ZERO),
        RulesPlugin { map, luck: 1 },
        ClientPlugin,
    ))
    .init_resource::<Bench>()
    .add_systems(PostStartup, prepare)
    .add_systems(Last, run);
    // Count the work of the graphics card too, not only its preparation.
    app.sub_app_mut(RenderApp).add_systems(
        Render,
        (|device: Res<RenderDevice>| {
            device
                .poll(PollType::wait_indefinitely())
                .expect("the graphics card answers");
        })
        .after(RenderSystems::Render),
    );
    app.run()
}

fn prepare(
    mut commands: Commands,
    camera: Single<Entity, With<Camera2d>>,
    mut images: ResMut<Assets<Image>>,
    mut state: ResMut<NextState<AppState>>,
) {
    let image = Image::new_target_texture(SIZE.x, SIZE.y, TextureFormat::Rgba8UnormSrgb, None);
    commands.entity(*camera).insert((
        RenderTarget::Image(images.add(image).into()),
        IsDefaultUiCamera,
    ));
    state.set(AppState::Playing);
}

/// The three animals in turn.
fn rider(index: usize) -> Riding {
    let animals = [ItemId::Horse, ItemId::FrostWolf, ItemId::VharokCub];
    let animal = animals[index % animals.len()];
    let mount = animal.def().mount.as_ref().expect("it is a mount");
    Riding {
        animal,
        health: Health::full(mount.health),
    }
}

fn run(
    mut commands: Commands,
    mut bench: ResMut<Bench>,
    map: Res<Map>,
    player: Single<(Entity, &mut Health, &mut Cooldowns), With<Player>>,
    minions: Query<&Position, (With<Minion>, Without<Player>)>,
    mut requests: MessageWriter<CastRequest>,
    mut exit: MessageWriter<AppExit>,
) {
    let (entity, mut health, mut cooldowns) = player.into_inner();
    health.current = health.max;
    let index = bench.frame / STOP;
    bench.frame += 1;
    let stops = WORLD_SIZE / STRIDE;
    if index < stops * stops {
        let stop = UVec2::new((index % stops) as u32, (index / stops) as u32);
        let position = (stop.as_vec2() + 0.5) * STRIDE as f32;
        commands
            .entity(entity)
            .insert((Position(position), Mover::default()));
        return;
    }
    let now = Instant::now();
    let center = if bench.is_above {
        ISLAND.center
    } else {
        map.arena.center
    };
    let Some(arrived) = bench.arrived else {
        commands
            .entity(entity)
            .insert((Position(center + Vec2::new(4.0, 2.5)), Mover::default()));
        bench.arrived = Some(now);
        return;
    };
    if cooldowns.is_ready(SpellId::HolyCircle) {
        cooldowns.clear();
        commands.entity(entity).insert(Mana::default());
        requests.write(CastRequest {
            caster: entity,
            spell: SpellId::HolyCircle,
            aim: Aim {
                point: center,
                unit: None,
            },
        });
    }
    let elapsed = now - arrived;
    if elapsed > WARM_UP
        && let Some(last) = bench.last
    {
        bench.frames.push((now - last).as_secs_f32() * 1000.0);
    }
    bench.last = Some(now);
    if elapsed < WARM_UP + MEASURE {
        return;
    }

    let mut frames = std::mem::take(&mut bench.frames);
    frames.sort_by(f32::total_cmp);
    let average = frames.iter().sum::<f32>() / frames.len() as f32;
    let slow = frames[frames.len() * 99 / 100];
    if bench.is_above {
        println!("on the island: twenty riders around a tower");
    } else {
        let near = minions
            .iter()
            .filter(|position| position.0.distance(center) < map.arena.radius)
            .count();
        println!("enemies in the arena: {near}, plus the dragon");
    }
    println!(
        "average frame: {average:.2} ms, {:.0} fps",
        1000.0 / average
    );
    println!("slowest 1%: {slow:.2} ms, {:.0} fps", 1000.0 / slow);
    if !bench.is_above {
        bench.is_above = true;
        bench.arrived = None;
        bench.last = None;
        for index in 0..19 {
            let angle = index as f32 * std::f32::consts::TAU / 19.0;
            let spot = ISLAND.center + Vec2::from_angle(angle) * 3.5;
            commands.spawn((Actor::new(ActorKind::Player, spot), rider(index)));
        }
        commands.entity(entity).insert(rider(19));
        return;
    }
    let memory = Command::new("footprint")
        .arg(std::process::id().to_string())
        .output()
        .map(|output| String::from_utf8_lossy(&output.stdout).into_owned())
        .unwrap_or_default();
    for line in memory.lines().filter(|line| line.contains("ootprint")) {
        println!("{}", line.trim());
    }
    exit.write(AppExit::Success);
}
