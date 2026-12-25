//! Drawing. It only reads the state of the game: removing this module would not
//! change what happens.

use bevy::{prelude::*, window::PrimaryWindow};

pub mod atlas;
pub mod effects;
pub mod frames;
pub mod ground;
pub mod signals;
pub mod sprites;

use crate::{
    GameSet,
    actors::{Player, Position},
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

/// Position before the last simulation step.
#[derive(Component, Clone, Copy, Debug)]
pub struct LastPosition(pub Vec2);

/// Ground position to draw in this frame, between the last two simulation steps.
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
                (interpolate, follow_player).chain().in_set(DrawSet::Place),
            )
            .add_plugins((
                sprites::SpritesPlugin,
                ground::GroundPlugin,
                signals::SignalsPlugin,
                effects::EffectsPlugin,
            ));
    }
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn((Camera2d, Msaa::Off));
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

fn remember_positions(mut characters: Query<(&Position, &mut LastPosition)>) {
    for (position, mut last) in &mut characters {
        last.0 = position.0;
    }
}

fn interpolate(
    time: Res<Time<Fixed>>,
    mut characters: Query<(&Position, &LastPosition, &mut Drawn)>,
) {
    let part = time.overstep_fraction();
    for (position, last, mut drawn) in &mut characters {
        drawn.0 = if position.0.distance(last.0) > TELEPORT {
            position.0
        } else {
            last.0.lerp(position.0, part)
        };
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
    player: Single<&Drawn, With<Player>>,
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
