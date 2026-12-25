//! Drawing. It only reads the state of the game: removing this module would not
//! change what happens.

use bevy::{
    prelude::*,
    sprite_render::{SpriteMeshMaterial, check_entities_needing_specialization},
    window::PrimaryWindow,
};

pub mod atlas;
pub mod battle;
pub mod effects;
pub mod frames;
pub mod ground;
pub mod names;
pub mod signals;
pub mod sprites;

use crate::{
    GameSet,
    actors::Position,
    config::{STEPS_PER_UPDATE, TICKS_PER_SECOND},
    net::Online,
    online::LocalPlayer,
    state::AppState,
    world::{iso::to_screen, random::Rng},
};

/// Rows of art pixels that must fit in the window, at most.
const VIEW_HEIGHT: f32 = 360.0;
/// The camera looks slightly above the player's feet.
const CAMERA_LIFT: f32 = 14.0;
/// Farther than this in one step means that a character was moved, not that it walked.
const TELEPORT: f32 = 2.0;

/// Order of the drawing systems in each frame.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DrawSet {
    /// Gives a look to what the rules created.
    Dress,
    /// Moves everything to its place, camera included.
    Place,
    /// Clicks and keys, which need the camera.
    Input,
    Effects,
}

/// Relation between art pixels and window.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct Zoom {
    /// Screen pixels for each art pixel, always a whole number so that they
    /// all have the same size.
    pub pixels: f32,
    /// World units for each logical pixel of the window.
    pub scale: f32,
}

impl Default for Zoom {
    fn default() -> Self {
        Self {
            pixels: 1.0,
            scale: 1.0,
        }
    }
}

/// Seconds of camera shake left.
#[derive(Resource, Default, Debug)]
pub struct Shake(pub f32);

/// Where a character is going on the screen, to draw the moments between two
/// known positions.
#[derive(Component, Clone, Copy, Debug)]
pub struct Glide {
    from: Vec2,
    to: Vec2,
    /// Seconds since `to` was received. Used only online.
    age: f32,
}

impl Glide {
    pub fn still(at: Vec2) -> Self {
        Self {
            from: at,
            to: at,
            age: 0.0,
        }
    }
}

/// Ground position to draw in this frame.
#[derive(Component, Clone, Copy, Debug)]
pub struct Drawn(pub Vec2);

pub struct RenderPlugin;

impl Plugin for RenderPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<atlas::Atlas>()
            .init_resource::<Zoom>()
            .init_resource::<Shake>()
            .insert_resource(ClearColor(Color::srgb_u8(24, 20, 37)))
            .configure_sets(
                Update,
                (
                    DrawSet::Dress,
                    DrawSet::Place,
                    DrawSet::Input,
                    DrawSet::Effects,
                )
                    .chain()
                    .run_if(in_state(AppState::Playing)),
            )
            .add_systems(Startup, spawn_camera)
            .add_systems(Update, fit_window.before(DrawSet::Dress))
            .add_systems(FixedUpdate, remember_positions.before(GameSet::World))
            .add_systems(
                Update,
                (
                    interpolate.run_if(not(resource_exists::<Online>)),
                    follow_updates.run_if(resource_exists::<Online>),
                    follow_player,
                )
                    .chain()
                    .in_set(DrawSet::Place),
            )
            .add_systems(
                PostUpdate,
                sort_moved_sprites
                    .after(TransformSystems::Propagate)
                    .before(check_entities_needing_specialization::<SpriteMeshMaterial>),
            )
            .add_plugins((
                sprites::SpritesPlugin,
                ground::GroundPlugin,
                names::NamesPlugin,
                signals::SignalsPlugin,
                effects::EffectsPlugin,
                battle::BattleRenderPlugin,
            ));
    }
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn((Camera2d, Msaa::Off));
}

/// Bevy 0.20 keeps the old drawing order of a sprite that only moved, so who
/// walks behind a tree could be drawn over it. To be removed with Bevy 0.21:
/// <https://github.com/bevyengine/bevy/pull/25708>.
fn sort_moved_sprites(mut moved: Query<&mut Mesh2d, (With<Sprite>, Changed<GlobalTransform>)>) {
    for mut mesh in &mut moved {
        mesh.set_changed();
    }
}

/// Picks the largest whole zoom that shows no more than [`VIEW_HEIGHT`] rows.
fn fit_window(
    window: Single<&Window, With<PrimaryWindow>>,
    mut zoom: ResMut<Zoom>,
    mut projection: Single<&mut Projection, With<Camera2d>>,
    mut ui_scale: ResMut<UiScale>,
) {
    let pixels = (window.physical_height() as f32 / VIEW_HEIGHT)
        .ceil()
        .max(1.0);
    let wanted = Zoom {
        pixels,
        scale: window.scale_factor() / pixels,
    };
    if *zoom == wanted {
        return;
    }
    *zoom = wanted;
    // The interface is designed for two logical pixels for each art pixel.
    ui_scale.0 = 0.5 / wanted.scale;
    if let Projection::Orthographic(projection) = &mut **projection {
        projection.scale = wanted.scale;
    }
}

fn remember_positions(online: Option<Res<Online>>, mut characters: Query<(&Position, &mut Glide)>) {
    if online.is_none() {
        for (position, mut glide) in &mut characters {
            glide.from = position.0;
        }
    }
}

/// Between the last two simulation steps.
fn interpolate(time: Res<Time<Fixed>>, mut characters: Query<(&Position, &Glide, &mut Drawn)>) {
    let part = time.overstep_fraction();
    for (position, glide, mut drawn) in &mut characters {
        drawn.0 = if position.0.distance(glide.from) > TELEPORT {
            position.0
        } else {
            glide.from.lerp(position.0, part)
        };
    }
}

/// The server tells the positions a few times per second: each one is reached
/// smoothly while the next one travels.
fn follow_updates(time: Res<Time>, mut characters: Query<(&Position, &mut Glide, &mut Drawn)>) {
    // A little longer than the wait, not to stop when an update is late.
    const TRIP: f32 = STEPS_PER_UPDATE as f32 / TICKS_PER_SECOND as f32 * 1.3;
    for (position, mut glide, mut drawn) in &mut characters {
        if glide.to != position.0 {
            let is_far = position.0.distance(drawn.0) > TELEPORT;
            *glide = Glide {
                from: if is_far { position.0 } else { drawn.0 },
                to: position.0,
                age: 0.0,
            };
        }
        glide.age += time.delta_secs();
        drawn.0 = glide.from.lerp(glide.to, (glide.age / TRIP).min(1.0));
    }
}

/// Screen position on whole art pixels.
pub fn snapped(ground: Vec2) -> Vec2 {
    to_screen(ground).round()
}

fn follow_player(
    time: Res<Time>,
    window: Single<&Window, With<PrimaryWindow>>,
    zoom: Res<Zoom>,
    player: Single<&Drawn, With<LocalPlayer>>,
    mut camera: Single<&mut Transform, With<Camera2d>>,
    mut shake: ResMut<Shake>,
    mut rng: Local<Option<Rng>>,
) {
    let mut center = snapped(player.0) + Vec2::new(0.0, CAMERA_LIFT);
    if shake.0 > 0.0 {
        shake.0 -= time.delta_secs();
        let rng = rng.get_or_insert(Rng::new(5));
        center += Vec2::new(rng.unit() * 5.0 - 2.5, rng.unit() * 5.0 - 2.5).round();
    }
    // With an odd number of screen pixels the middle falls between two of them.
    let odd = Vec2::new(
        (window.physical_width() % 2) as f32,
        (window.physical_height() % 2) as f32,
    );
    center += odd * 0.5 / zoom.pixels;
    camera.translation = center.extend(camera.translation.z);
}
