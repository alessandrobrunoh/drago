//! The 3D models made by `tools/models`, as the game draws them.
//!
//! `cargo run --features dev --example models`: a window with the four
//! characters that turn. `--crowd` puts 20 against 20 and prints how fast they
//! are drawn: `--no-shadows`, `--no-msaa`, `--no-bloom`, `--no-sky`, `--no-far`
//! (the skins with few triangles) and `--no-fighters` say what costs the most. `--pictures <folder>` saves some pictures. Both work without
//! a window.

use std::{
    f32::consts::PI,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, Instant},
};

use bevy::{
    app::ScheduleRunnerPlugin,
    asset::RenderAssetUsages,
    audio::AudioPlugin,
    camera::{Exposure, RenderTarget},
    core_pipeline::tonemapping::Tonemapping,
    image::ImageSamplerDescriptor,
    light::{CascadeShadowConfigBuilder, GeneratedEnvironmentMapLight},
    post_process::bloom::Bloom,
    prelude::*,
    render::{
        Render, RenderApp, RenderSystems,
        render_resource::{
            Extent3d, PollType, TextureDimension, TextureFormat, TextureViewDescriptor,
            TextureViewDimension,
        },
        renderer::RenderDevice,
        view::screenshot::{Screenshot, save_to_disk},
    },
    time::TimeUpdateStrategy,
    window::{ExitCondition, PresentMode},
    winit::WinitPlugin,
    world_serialization::WorldInstanceReady,
};
use drago_client::models::{Closeup, ModelsPlugin, Waiting};

/// A character, what it holds, and the first clip of that weapon: every file
/// has the clips of the great sword, the sabre, the staff and the bow.
const HEROES: [(&str, &str, usize); 5] = [
    ("tank", "flamberge", 0),
    ("fire", "sabre", 6),
    ("holy", "rod", 12),
    ("arcane", "crook", 12),
    ("fire", "longbow", 18),
];
/// The clips of every weapon, in the order of the file.
const CLIPS: [&str; 6] = ["idle", "run", "attack", "cast", "hit", "death"];
/// Metres between the characters of a line.
const GAP: f32 = 1.75;
const COUNTED: usize = 60;
/// Pictures reach the video card some frames after the model.
const WARM_UP: usize = 120;
/// Size of the pictures.
const SIZE: UVec2 = UVec2::new(2200, 1000);

/// A picture: its name, the clip, the second of the clip, where the camera is
/// and what it looks at.
struct Shot(&'static str, usize, f32, Vec3, Vec3);

const SHOTS: [Shot; 7] = [
    Shot(
        "davanti",
        0,
        0.4,
        Vec3::new(0.0, 1.7, 7.6),
        Vec3::new(0.0, 0.95, 0.0),
    ),
    Shot(
        "dietro",
        0,
        0.4,
        Vec3::new(0.0, 2.0, -7.6),
        Vec3::new(0.0, 0.95, 0.0),
    ),
    Shot(
        "corsa",
        1,
        0.16,
        Vec3::new(3.5, 1.7, 7.2),
        Vec3::new(0.0, 0.95, 0.0),
    ),
    Shot(
        "colpo-1",
        2,
        0.28,
        Vec3::new(3.5, 1.7, 7.2),
        Vec3::new(0.0, 1.05, 0.0),
    ),
    Shot(
        "colpo-2",
        2,
        0.46,
        Vec3::new(3.5, 1.7, 7.2),
        Vec3::new(0.0, 0.95, 0.0),
    ),
    Shot(
        "magia",
        3,
        0.5,
        Vec3::new(3.5, 1.7, 7.2),
        Vec3::new(0.0, 1.1, 0.0),
    ),
    Shot(
        "gioco",
        0,
        0.4,
        Vec3::new(6.5, 12.2, 6.5),
        Vec3::new(0.0, 0.5, 0.0),
    ),
];

#[derive(Resource, Clone)]
struct Options {
    is_crowd: bool,
    pictures: Option<PathBuf>,
    /// What has been turned off, to measure the rest.
    off: Vec<String>,
}

impl Options {
    fn has(&self, part: &str) -> bool {
        !self.off.iter().any(|off| off == part)
    }

    /// The speed is measured without a window, which has its own delays.
    fn is_headless(&self) -> bool {
        self.is_crowd || self.pictures.is_some()
    }
}

struct Moves {
    graph: Handle<AnimationGraph>,
    nodes: Vec<AnimationNodeIndex>,
}

/// The movements of each of [`HEROES`].
#[derive(Resource)]
struct AllMoves(Vec<Moves>);

#[derive(Component)]
struct Fighter {
    /// Which of [`HEROES`].
    hero: usize,
    is_red: bool,
    clip: usize,
    start: f32,
}

fn main() -> AppExit {
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    let options = Options {
        is_crowd: arguments.iter().any(|word| word == "--crowd"),
        pictures: arguments
            .iter()
            .position(|word| word == "--pictures")
            .and_then(|at| arguments.get(at + 1))
            .map(PathBuf::from),
        off: arguments
            .iter()
            .filter_map(|word| word.strip_prefix("--no-"))
            .map(str::to_owned)
            .collect(),
    };
    let is_headless = options.is_headless();
    let mut app = App::new();
    let plugins = DefaultPlugins
        .set(WindowPlugin {
            primary_window: (!is_headless).then(|| Window {
                title: "Modelli".to_owned(),
                resolution: (1920, 1080).into(),
                present_mode: PresentMode::AutoNoVsync,
                ..default()
            }),
            exit_condition: if is_headless {
                ExitCondition::DontExit
            } else {
                ExitCondition::OnPrimaryClosed
            },
            ..default()
        })
        .set(ImagePlugin {
            default_sampler: smooth(),
        });
    if is_headless {
        app.add_plugins(plugins.disable::<AudioPlugin>().disable::<WinitPlugin>())
            .add_plugins(ScheduleRunnerPlugin::run_loop(Duration::ZERO))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                16,
            )));
        if let Some(render) = app.get_sub_app_mut(RenderApp) {
            render.add_systems(Render, wait_for_card.in_set(RenderSystems::Cleanup));
        }
    } else {
        app.add_plugins(plugins);
    }
    app.insert_resource(options)
        .insert_resource(ClearColor(Color::srgb(0.33, 0.35, 0.4)))
        .add_systems(Startup, (load_moves, set_stage, place_fighters).chain())
        .add_plugins(ModelsPlugin)
        .add_systems(Update, (dress_red, turn, take_pictures, count_frames))
        .run()
}

/// A frame is over when the video card has drawn it, not when it was asked to.
fn wait_for_card(device: Res<RenderDevice>) {
    let start = Instant::now();
    device
        .poll(PollType::wait_indefinitely())
        .expect("the video card answers");
    let spent = u64::try_from(start.elapsed().as_micros()).unwrap_or(u64::MAX);
    WAITED.fetch_add(spent, Ordering::Relaxed);
}

/// Microseconds spent waiting for the video card since the last count.
static WAITED: AtomicU64 = AtomicU64::new(0);

fn smooth() -> ImageSamplerDescriptor {
    ImageSamplerDescriptor {
        anisotropy_clamp: 8,
        ..ImageSamplerDescriptor::linear()
    }
}

fn load_moves(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    let moves = HEROES.map(|(hero, _, first)| {
        let clips = (first..first + CLIPS.len())
            .map(|clip| assets.load(GltfAssetLabel::Animation(clip).from_asset(file(hero))));
        let (graph, nodes) = AnimationGraph::from_clips(clips);
        Moves {
            graph: graphs.add(graph),
            nodes,
        }
    });
    commands.insert_resource(AllMoves(moves.into()));
}

fn file(model: &str) -> String {
    format!("models/{model}.glb")
}

/// A sky to be mirrored by the metal: a sun on one side, a cold light behind,
/// brown ground below.
fn sky() -> Image {
    const SIDE: u32 = 64;
    let mut bytes = Vec::with_capacity((SIDE * SIDE * 6 * 8) as usize);
    let sun = Vec3::new(0.55, 0.62, 0.56).normalize();
    let back = Vec3::new(-0.7, 0.35, -0.62).normalize();
    for face in 0..6 {
        for y in 0..SIDE {
            for x in 0..SIDE {
                let u = (x as f32 + 0.5) / SIDE as f32 * 2.0 - 1.0;
                let v = (y as f32 + 0.5) / SIDE as f32 * 2.0 - 1.0;
                let way = match face {
                    0 => Vec3::new(1.0, -v, -u),
                    1 => Vec3::new(-1.0, -v, u),
                    2 => Vec3::new(u, 1.0, v),
                    3 => Vec3::new(u, -1.0, -v),
                    4 => Vec3::new(u, -v, 1.0),
                    _ => Vec3::new(-u, -v, -1.0),
                }
                .normalize();
                let ground = Vec3::new(0.16, 0.12, 0.085);
                let horizon = Vec3::new(0.95, 0.78, 0.62);
                let top = Vec3::new(0.3, 0.42, 0.66);
                let mut light = if way.y < 0.0 {
                    horizon.lerp(ground, (-way.y * 5.0).min(1.0))
                } else {
                    horizon.lerp(top, way.y.powf(0.55))
                };
                light += Vec3::new(1.0, 0.82, 0.6) * 9.0 * way.dot(sun).max(0.0).powi(60);
                light += Vec3::new(0.5, 0.7, 1.0) * 2.4 * way.dot(back).max(0.0).powi(14);
                for channel in [light.x, light.y, light.z, 1.0] {
                    bytes.extend_from_slice(&half::f16::from_f32(channel).to_le_bytes());
                }
            }
        }
    }
    let size = Extent3d {
        width: SIDE,
        height: SIDE,
        depth_or_array_layers: 6,
    };
    let mut image = Image::new(
        size,
        TextureDimension::D2,
        bytes,
        TextureFormat::Rgba16Float,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_view_descriptor = Some(TextureViewDescriptor {
        dimension: Some(TextureViewDimension::Cube),
        ..default()
    });
    image
}

#[derive(Resource)]
struct Canvas(Handle<Image>);

fn set_stage(
    mut commands: Commands,
    options: Res<Options>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let place = if options.is_crowd {
        Transform::from_xyz(13.5, 25.0, 13.5).looking_at(Vec3::ZERO, Vec3::Y)
    } else {
        Transform::from_xyz(0.0, 2.2, 8.0).looking_at(Vec3::Y, Vec3::Y)
    };
    let mut camera = commands.spawn((
        Camera3d::default(),
        Projection::from(PerspectiveProjection {
            fov: 30_f32.to_radians(),
            ..default()
        }),
        place,
        Exposure { ev100: 9.7 },
        // The painted colours have to stay as they are.
        Tonemapping::KhronosPbrNeutral,
        if options.has("msaa") {
            Msaa::Sample4
        } else {
            Msaa::Off
        },
    ));
    if options.has("bloom") {
        camera.insert(Bloom::NATURAL);
    }
    if options.has("sky") {
        camera.insert(GeneratedEnvironmentMapLight {
            environment_map: images.add(sky()),
            intensity: 900.0,
            ..default()
        });
    }
    if options.is_headless() {
        let canvas = images.add(Image::new_target_texture(
            SIZE.x,
            SIZE.y,
            TextureFormat::Rgba8UnormSrgb,
            None,
        ));
        camera.insert(RenderTarget::Image(canvas.clone().into()));
        commands.insert_resource(Canvas(canvas));
    }
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(1.0, 0.9, 0.76),
            illuminance: 5200.0,
            shadow_maps_enabled: options.has("shadows"),
            ..default()
        },
        Transform::from_xyz(5.0, 6.5, 5.0).looking_at(Vec3::ZERO, Vec3::Y),
        CascadeShadowConfigBuilder {
            num_cascades: 1,
            maximum_distance: if options.is_crowd { 60.0 } else { 14.0 },
            ..default()
        }
        .build(),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(120.0, 120.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.27, 0.25, 0.2),
            perceptual_roughness: 0.95,
            ..default()
        })),
    ));
}

fn place_fighters(mut commands: Commands, assets: Res<AssetServer>, options: Res<Options>) {
    let mut place = |hero: usize, at: Transform, is_red: bool, clip: usize, start: f32| {
        let body = assets.load(GltfAssetLabel::Scene(0).from_asset(file(HEROES[hero].0)));
        let mut fighter = commands.spawn((
            WorldAssetRoot(body),
            at,
            Fighter {
                hero,
                is_red,
                clip,
                start,
            },
        ));
        fighter.observe(prepare);
        if !(options.is_crowd && options.has("far")) {
            fighter.insert(Closeup);
        }
    };
    if options.is_crowd {
        let count: u8 = if options.has("fighters") { 40 } else { 0 };
        for number in 0..count {
            let is_red = number >= 20;
            let line = f32::from(number % 20);
            let side = if is_red { 1.0 } else { -1.0 };
            let at = Vec3::new(
                side * (1.1 + (line / 7.0).floor() * 1.7),
                0.0,
                (line % 7.0 - 3.0) * 1.7,
            );
            let turn = Quat::from_rotation_y(-side * PI / 2.0);
            place(
                usize::from(number) % HEROES.len(),
                Transform::from_translation(at).with_rotation(turn),
                is_red,
                usize::from(number) % CLIPS.len(),
                line * 0.13,
            );
        }
    } else {
        for hero in 0..HEROES.len() {
            let x = (hero as f32 - (HEROES.len() - 1) as f32 / 2.0) * GAP;
            place(
                hero,
                Transform::from_xyz(x, 0.0, 0.0),
                hero % 2 == 1,
                0,
                0.0,
            );
        }
    }
}

/// Starts the movements and puts the weapon in the hand.
fn prepare(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    children: Query<&Children>,
    names: Query<&Name>,
    fighters: Query<&Fighter>,
    mut players: Query<&mut AnimationPlayer>,
    moves: Res<AllMoves>,
    assets: Res<AssetServer>,
) {
    let Ok(fighter) = fighters.get(ready.entity) else {
        return;
    };
    let moves = &moves.0[fighter.hero];
    for child in children.iter_descendants(ready.entity) {
        if let Ok(mut player) = players.get_mut(child) {
            player
                .play(moves.nodes[fighter.clip])
                .repeat()
                .seek_to(fighter.start);
            commands
                .entity(child)
                .insert(AnimationGraphHandle(moves.graph.clone()));
        }
        if names.get(child).is_ok_and(|name| name.as_str() == "weapon") {
            let weapon = file(HEROES[fighter.hero].1);
            commands.entity(child).with_child(WorldAssetRoot(
                assets.load(GltfAssetLabel::Scene(0).from_asset(weapon)),
            ));
        }
    }
}

/// The red side wears the same body with another picture.
fn dress_red(
    mut commands: Commands,
    fighters: Query<(Entity, &Fighter)>,
    children: Query<&Children>,
    worn: Query<&MeshMaterial3d<StandardMaterial>, With<bevy::mesh::skinning::SkinnedMesh>>,
    assets: Res<AssetServer>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut reds: Local<[Option<Handle<StandardMaterial>>; HEROES.len()]>,
    mut done: Local<bevy::platform::collections::HashSet<Entity>>,
) {
    for (fighter, look) in &fighters {
        if !look.is_red || done.contains(&fighter) {
            continue;
        }
        let red = &mut reds[look.hero];
        for child in children.iter_descendants(fighter) {
            let Ok(MeshMaterial3d(material)) = worn.get(child) else {
                continue;
            };
            if red.is_none() {
                let Some(blue) = materials.get(material) else {
                    continue;
                };
                let mut other = blue.clone();
                let picture = format!("models/{}-red.png", HEROES[look.hero].0);
                other.base_color_texture = Some(assets.load(picture));
                *red = Some(materials.add(other));
            }
            if let Some(red) = red.clone() {
                commands.entity(child).insert(MeshMaterial3d(red));
                done.insert(fighter);
            }
        }
    }
}

fn turn(
    options: Res<Options>,
    time: Res<Time>,
    mut fighters: Query<&mut Transform, With<Fighter>>,
) {
    if options.is_crowd || options.pictures.is_some() {
        return;
    }
    for mut place in &mut fighters {
        place.rotate_y(0.5 * time.delta_secs());
    }
}

/// One picture every few frames: the pose, the camera, then the shot.
fn take_pictures(
    mut commands: Commands,
    options: Res<Options>,
    canvas: Option<Res<Canvas>>,
    moves: Res<AllMoves>,
    fighters: Query<(Entity, &Fighter)>,
    children: Query<&Children>,
    mut players: Query<&mut AnimationPlayer>,
    mut camera: Single<&mut Transform, With<Camera3d>>,
    names: Query<&Name>,
    mut frame: Local<usize>,
    mut exit: MessageWriter<AppExit>,
) {
    const PAUSE: usize = 12;
    let (Some(folder), Some(canvas), false) = (&options.pictures, canvas, options.is_crowd) else {
        return;
    };
    let is_armed = |weapon: &str| names.iter().any(|name| name.as_str() == weapon);
    if !HEROES.iter().all(|(_, weapon, _)| is_armed(weapon)) {
        return;
    }
    *frame += 1;
    let Some(at) = frame.checked_sub(WARM_UP) else {
        return;
    };
    let Some(Shot(name, clip, second, from, to)) = SHOTS.get(at / PAUSE) else {
        if at / PAUSE > SHOTS.len() + 4 {
            exit.write(AppExit::Success);
        }
        return;
    };
    **camera = Transform::from_translation(*from).looking_at(*to, Vec3::Y);
    for (body, fighter) in &fighters {
        for child in children.iter_descendants(body) {
            if let Ok(mut player) = players.get_mut(child) {
                player.stop_all();
                let node = moves.0[fighter.hero].nodes[*clip];
                player.play(node).seek_to(*second).pause();
            }
        }
    }
    if at % PAUSE == PAUSE - 2 {
        std::fs::create_dir_all(folder).expect("the folder of the pictures can be made");
        commands
            .spawn(Screenshot::image(canvas.0.clone()))
            .observe(save_to_disk(folder.join(format!("{name}.png"))));
    }
}

/// Prints the speed every [`COUNTED`] frames, and leaves after five times. It
/// starts when all the characters are there.
fn count_frames(
    mut commands: Commands,
    options: Res<Options>,
    canvas: Option<Res<Canvas>>,
    ready: Query<(), With<AnimationGraphHandle>>,
    waiting: Res<Waiting>,
    mut warm: Local<usize>,
    mut last: Local<Option<Instant>>,
    mut frames: Local<Vec<f32>>,
    mut times: Local<usize>,
    mut exit: MessageWriter<AppExit>,
) {
    let is_loaded = waiting.is_empty() && (ready.count() == 40 || !options.has("fighters"));
    if !options.is_crowd || !is_loaded {
        return;
    }
    *warm += 1;
    if *warm < WARM_UP + 30 {
        return;
    }
    // Not the clock of Bevy: without a window it is a false one.
    let now = Instant::now();
    if let Some(last) = last.replace(now) {
        frames.push(now.duration_since(last).as_secs_f32() * 1000.0);
    }
    if frames.len() < COUNTED {
        return;
    }
    frames.sort_by(f32::total_cmp);
    println!(
        "typical {:.1} ms, slowest {:.1} ms, of which {:.1} ms waiting for the video card",
        frames[COUNTED / 2],
        frames[COUNTED - 1],
        WAITED.swap(0, Ordering::Relaxed) as f32 / 1000.0 / COUNTED as f32,
    );
    frames.clear();
    *times += 1;
    if let (2, Some(folder), Some(canvas)) = (*times, &options.pictures, canvas) {
        std::fs::create_dir_all(folder).expect("the folder of the pictures can be made");
        commands
            .spawn(Screenshot::image(canvas.0.clone()))
            .observe(save_to_disk(folder.join("folla.png")));
    }
    if *times == 5 {
        exit.write(AppExit::Success);
    }
}
