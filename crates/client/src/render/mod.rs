//! Drawing. It only reads the state of the game: removing this module would not
//! change what happens.

use bevy::{
    prelude::*,
    sprite_render::{SpriteMeshMaterial, check_entities_needing_specialization},
    window::PrimaryWindow,
};

pub mod atlas;
pub mod battle;
mod cover;
pub mod effects;
pub mod frames;
pub mod ground;
pub mod names;
pub mod signals;
pub mod sprites;
mod tiles;

use crate::{
    GameSet,
    actors::Position,
    config::{STEPS_PER_UPDATE, TICKS_PER_SECOND},
    net::Online,
    online::LocalPlayer,
    settings::Settings,
    state::AppState,
    world::grid::Map,
};

/// Rows of art pixels that must fit in the window, at most.
const VIEW_HEIGHT: f32 = 270.0;
/// The camera looks slightly above the player's feet.
const CAMERA_LIFT: f32 = 11.0;
/// How fast the camera reaches the player: higher is stiffer.
const CAMERA_PULL: f32 = 11.0;
/// The camera jumps when the player is farther than this, in art pixels.
const CAMERA_JUMP: f32 = 120.0;
/// Farther than this in one step means that a character was moved, not that it walked.
const TELEPORT: f32 = 2.0;
/// Size of an icon and of the interface, in units for each art pixel.
const INTERFACE_ZOOM: f32 = 3.0;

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

impl Zoom {
    /// Moves a point to the nearest screen pixel. What moves uses it instead of
    /// [`snapped`]: steps of a whole art pixel would look jerky.
    pub fn fit(&self, at: Vec2) -> Vec2 {
        (at * self.pixels).round() / self.pixels
    }
}

/// Where the camera looks. It follows the player with a little delay.
#[derive(Resource, Clone, Copy, Debug, Default)]
struct Focus {
    /// Exact point, and the same point on the pixels of the screen.
    exact: Vec2,
    fitted: Vec2,
}

/// Movement of the camera after a blow.
#[derive(Resource, Default, Debug)]
pub struct Shake {
    /// From 0 to 1, it fades on its own.
    strength: f32,
    /// Push in one direction, in art pixels.
    push: Vec2,
}

impl Shake {
    /// The strongest one wins: many blows together do not add up.
    pub fn add(&mut self, strength: f32) {
        self.strength = self.strength.max(strength);
    }

    pub fn push(&mut self, push: Vec2) {
        self.push = push;
    }

    /// Shift of the camera in this frame.
    fn advance(&mut self, seconds: f32, clock: f32) -> Vec2 {
        const FADE: f32 = 2.6;
        const REACH: f32 = 6.0;
        self.strength = (self.strength - FADE * seconds).max(0.0);
        self.push *= (-14.0 * seconds).exp();
        let wave = Vec2::new((clock * 71.0).sin(), (clock * 97.0 + 1.0).sin());
        wave * self.strength.powi(2) * REACH + self.push
    }
}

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
            .init_resource::<Focus>()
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
                cover::CoverPlugin,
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
    ui_scale.0 = 1.0 / (INTERFACE_ZOOM * wanted.scale);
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

/// Screen position on whole art pixels, for everything that never moves.
pub fn snapped(map: &Map, ground: Vec2) -> Vec2 {
    map.to_screen(ground).round()
}

/// Place of a picture that stands on the ground, over what is behind it.
pub fn standing(map: &Map, ground: Vec2) -> Transform {
    Transform::from_translation(snapped(map, ground).extend(map.depth(ground)))
}

fn follow_player(
    time: Res<Time>,
    map: Res<Map>,
    window: Single<&Window, With<PrimaryWindow>>,
    zoom: Res<Zoom>,
    settings: Res<Settings>,
    player: Single<&Drawn, With<LocalPlayer>>,
    mut camera: Single<&mut Transform, With<Camera2d>>,
    mut focus: ResMut<Focus>,
    mut shake: ResMut<Shake>,
) {
    let target = map.to_screen(player.0);
    let away = target - focus.exact;
    if away.length() > CAMERA_JUMP {
        focus.exact = target;
    } else {
        focus.exact += away * (1.0 - (-CAMERA_PULL * time.delta_secs()).exp());
    }
    focus.fitted = zoom.fit(focus.exact);

    let level = f32::from(settings.shake) / 5.0;
    let shift = shake.advance(time.delta_secs(), time.elapsed_secs()) * level;
    // With an odd number of screen pixels the middle falls between two of them.
    let odd = Vec2::new(
        (window.physical_width() % 2) as f32,
        (window.physical_height() % 2) as f32,
    );
    let center =
        focus.fitted + Vec2::new(0.0, CAMERA_LIFT) + zoom.fit(shift) + odd * 0.5 / zoom.pixels;
    camera.translation = center.extend(camera.translation.z);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shake_fades_and_never_goes_far() {
        let mut shake = Shake::default();
        shake.add(0.4);
        shake.add(1.0);
        shake.add(0.2);
        let mut farthest = 0.0_f32;
        for step in 0..60 {
            let shift = shake.advance(1.0 / 60.0, step as f32 / 60.0);
            farthest = farthest.max(shift.length());
        }
        assert!((1.0..9.0).contains(&farthest), "{farthest}");
        assert_eq!(shake.strength, 0.0);
    }

    #[test]
    fn moving_things_stay_on_screen_pixels() {
        let zoom = Zoom {
            pixels: 4.0,
            scale: 0.25,
        };
        assert_eq!(zoom.fit(Vec2::new(10.3, -2.1)), Vec2::new(10.25, -2.0));
    }
}
