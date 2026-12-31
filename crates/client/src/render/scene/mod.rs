//! The world in three dimensions. One tile is one metre, `x` and `z` are the
//! ground of the rules and `y` goes up.
//!
//! Its camera looks at the middle of what the flat one sees, with the same zoom,
//! but from higher and with a true perspective. Names, bars and the mouse live in
//! the flat world over this one: see [`lens`] for where they meet.

pub mod effects;
pub mod ground;
pub mod lens;
mod mipmaps;
pub mod objects;
pub mod paint;
pub mod people;
pub mod props;
pub mod relief;
pub mod shapes;
mod sky;

use std::f32::consts::FRAC_1_SQRT_2;

use bevy::{
    camera::RenderTarget,
    core_pipeline::tonemapping::{DebandDither, Tonemapping},
    ecs::system::SystemParam,
    image::ImageSampler,
    light::{
        CascadeShadowConfig, CascadeShadowConfigBuilder, DirectionalLightShadowMap,
        ShadowFilteringMethod,
    },
    prelude::*,
    render::render_resource::TextureFormat,
    window::PrimaryWindow,
};

use super::{CAMERA_JUMP, CAMERA_PULL, DrawSet, Drawn};
use crate::{
    online::LocalPlayer,
    world::{
        grid::Map,
        iso::{STEP_HEIGHT, TILE_HEIGHT, TILE_WIDTH},
    },
};
use lens::Lens;

/// Pixels of the flat world for a metre that lies across the view.
pub const PIXELS: f32 = TILE_WIDTH * FRAC_1_SQRT_2;
/// Pixels of the picture where the scene is drawn. A large screen has four times
/// as many, but flat colours do not need them, and they cost more than all the
/// rest. The next ones are for a computer that cannot keep up.
const MOST_PIXELS: [f32; 3] = [1_600_000.0, 1_200_000.0, 900_000.0];
/// Seconds of an average frame that is too slow, and how long it is watched for.
const SLOW: f32 = 0.02;
const WATCHED: f32 = 3.0;
/// Depth of that picture in the flat world: behind everything.
const BEHIND: f32 = -990.0;

/// Metres between two heights of the ground.
pub fn step() -> f32 {
    STEP_HEIGHT / pixels_of_height()
}

/// Pixels of the flat world for a metre that stands on the ground. Tiles are less
/// tall than wide there, as if they were seen from a lower place than here.
pub fn pixels_of_height() -> f32 {
    let sine = TILE_HEIGHT / TILE_WIDTH;
    PIXELS * (1.0 - sine * sine).sqrt()
}

/// Where a position of the ground is in the scene.
pub fn stand(map: &Map, ground: Vec2) -> Vec3 {
    Vec3::new(ground.x, map.height(ground) * step(), ground.y)
}

/// Turn of a model that looks along a direction of the ground: models look at
/// the positive `z`.
pub fn turned(heading: f32) -> Quat {
    Quat::from_rotation_y(std::f32::consts::FRAC_PI_2 - heading)
}

/// From the camera into the scene.
pub fn view_direction() -> Vec3 {
    lens::way()
}

/// The camera that draws the scene, under the flat one.
#[derive(Component)]
pub struct SceneCamera;

/// The picture where the scene is drawn, that then fills the screen.
#[derive(Resource)]
pub struct Canvas {
    size: UVec2,
    /// Its pixels for each one of the screen.
    pub part: f32,
    /// Which one of [`MOST_PIXELS`] it has.
    rank: usize,
}

/// Shows the [`Canvas`] in the flat world.
#[derive(Component)]
struct Backdrop;

/// Whether all that was asked for is there, to be seen.
#[derive(SystemParam)]
pub struct Curtain<'w> {
    library: Res<'w, props::Library>,
    wardrobe: Option<Res<'w, people::Wardrobe>>,
    painted: Option<Res<'w, ground::Painted>>,
    pictures: Res<'w, mipmaps::Waiting>,
}

impl Curtain<'_> {
    pub fn is_open(&self) -> bool {
        self.painted.is_none()
            && self.pictures.is_empty()
            && !self.library.is_loading()
            && self
                .wardrobe
                .as_ref()
                .is_some_and(|wardrobe| wardrobe.is_ready())
    }
}

pub struct ScenePlugin;

impl Plugin for ScenePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            mipmaps::MipmapsPlugin,
            paint::PaintPlugin,
            ground::GroundScenePlugin,
            props::PropsPlugin,
            objects::ObjectsPlugin,
            people::PeoplePlugin,
            sky::SkyPlugin,
            effects::SceneEffectsPlugin,
        ))
        .init_resource::<Lens>()
        .insert_resource(DirectionalLightShadowMap { size: 2048 })
        .insert_resource(Canvas {
            size: UVec2::ZERO,
            part: 1.0,
            rank: 0,
        })
        .add_systems(Startup, light_up)
        .add_systems(
            Update,
            (keep_up, follow_flat_camera)
                .chain()
                .in_set(DrawSet::Place)
                .after(super::follow_player),
        );
    }
}

fn light_up(mut commands: Commands) {
    commands.spawn((
        SceneCamera,
        Camera3d::default(),
        // Drawn first, and only once its picture has a size.
        Camera {
            order: -1,
            is_active: false,
            ..default()
        },
        Msaa::Sample4,
        Projection::from(PerspectiveProjection::default()),
        Transform::default(),
        // The colours are those of the files, as they are.
        Tonemapping::None,
        DebandDither::Disabled,
        ShadowFilteringMethod::Hardware2x2,
    ));
    commands.spawn((
        Backdrop,
        Sprite::default(),
        Transform::default(),
        Visibility::Hidden,
    ));
    // From the top left of the screen, a little in front: shadows fall beside
    // people and never hide the ground they are about to step on.
    let sun = Vec3::new(-0.35, 1.25, 0.95);
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(1.0, 0.93, 0.82),
            illuminance: 5200.0,
            shadow_maps_enabled: true,
            shadow_normal_bias: 1.2,
            ..default()
        },
        shadows_at(Lens::default().distance()),
        Transform::from_translation(sun).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

/// How large the picture of the scene is on a screen, and its part of it.
fn canvas_for(screen: UVec2, rank: usize) -> Canvas {
    let screen = screen.max(UVec2::ONE).as_vec2();
    let part = (MOST_PIXELS[rank] / screen.element_product())
        .sqrt()
        .min(1.0);
    Canvas {
        size: (screen * part).round().as_uvec2().max(UVec2::ONE),
        part,
        rank,
    }
}

/// Frames that are slow for a while take pixels away from the scene. They never
/// come back while the game is open, or its picture would change all the time.
fn keep_up(
    time: Res<Time<Real>>,
    curtain: Curtain,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut canvas: ResMut<Canvas>,
    mut watched: Local<(f32, u32)>,
) {
    let seconds = time.delta_secs();
    let is_seen = windows.single().is_ok_and(|window| window.focused);
    // Something stopped everything for an instant: it was not the drawing.
    if !is_seen || !curtain.is_open() || seconds > 0.25 {
        *watched = (0.0, 0);
        return;
    }
    watched.0 += seconds;
    watched.1 += 1;
    if watched.0 >= WATCHED {
        if is_slow(*watched) && canvas.rank + 1 < MOST_PIXELS.len() {
            canvas.rank += 1;
        }
        *watched = (0.0, 0);
    }
}

fn is_slow((seconds, frames): (f32, u32)) -> bool {
    seconds / frames.max(1) as f32 > SLOW
}

type Flat = (With<Camera2d>, Without<SceneCamera>);
type SceneParts = (
    &'static mut Camera,
    &'static mut Transform,
    &'static mut Projection,
    &'static mut RenderTarget,
);

/// The same middle and the same zoom of the flat camera, that shows what this one
/// has drawn behind all the rest.
fn follow_flat_camera(
    flat: Single<(&Camera, &Transform, &Projection), Flat>,
    scene: Single<SceneParts, (With<SceneCamera>, Without<Backdrop>)>,
    backdrop: Single<
        (&mut Sprite, &mut Transform, &mut Visibility),
        (With<Backdrop>, Without<Camera>),
    >,
    mut shadows: Query<&mut CascadeShadowConfig, With<DirectionalLight>>,
    ground: GroundLevel,
    (mut canvas, mut lens): (ResMut<Canvas>, ResMut<Lens>),
    mut images: ResMut<Assets<Image>>,
    mut level: Local<Level>,
) {
    let (window, from, seen) = flat.into_inner();
    let (mut camera, mut place, mut projection, mut target) = scene.into_inner();
    let (mut sprite, mut sheet, mut visibility) = backdrop.into_inner();
    // Nothing while the window is minimized.
    let (Some(screen), Some(points), Projection::Orthographic(seen)) = (
        window.physical_viewport_size(),
        window.logical_viewport_size(),
        seen,
    ) else {
        return;
    };
    let wanted = canvas_for(screen, canvas.rank);
    if canvas.size != wanted.size {
        let mut image = Image::new_target_texture(
            wanted.size.x,
            wanted.size.y,
            TextureFormat::Rgba8UnormSrgb,
            None,
        );
        image.data = None;
        image.sampler = ImageSampler::linear();
        // A new one: what already shows the old one would not see it grow.
        let image = images.add(image);
        sprite.image = image.clone();
        *target = RenderTarget::Image(image.into());
        *visibility = Visibility::Visible;
        *canvas = wanted;
    }

    if camera.is_active != window.is_active {
        camera.is_active = window.is_active;
    }

    let area = points * seen.scale;
    if sprite.custom_size != Some(area) {
        sprite.custom_size = Some(area);
    }
    let center = from.translation.truncate();
    sheet.set_if_neq(Transform::from_translation(center.extend(BEHIND)));

    *lens = Lens::aimed(center, ground.follow(&mut level, center), area);
    place.set_if_neq(Transform::from_translation(lens.eye()).looking_to(view_direction(), Vec3::Y));
    let distance = lens.distance();
    if level.distance != distance {
        level.distance = distance;
        *projection = Projection::from(PerspectiveProjection {
            fov: lens::ANGLE,
            near: 0.5,
            // The clouds under the island are far below the ground.
            far: distance * 1.3 + 50.0,
            ..default()
        });
        for mut shadows in &mut shadows {
            *shadows = shadows_at(distance);
        }
    }
}

/// All that is seen is about as far from the camera: one map is enough.
fn shadows_at(distance: f32) -> CascadeShadowConfig {
    CascadeShadowConfigBuilder {
        num_cascades: 1,
        // From the top of the nearest trees to the far edge of the screen.
        minimum_distance: (distance * 0.8 - 7.0).max(0.5),
        maximum_distance: distance * 1.26 + 1.0,
        ..default()
    }
    .build()
}

/// What the camera remembers from the frame before.
#[derive(Default)]
struct Level {
    center: Vec2,
    /// Steps of the ground it looks at.
    height: f32,
    distance: f32,
}

/// How high the ground in the middle of the screen is.
#[derive(SystemParam)]
struct GroundLevel<'w, 's> {
    time: Res<'w, Time>,
    map: Res<'w, Map>,
    player: Query<'w, 's, &'static Drawn, With<LocalPlayer>>,
}

impl GroundLevel<'_, '_> {
    /// As fast as the camera itself, or the ground would jump under a cliff.
    fn follow(&self, level: &mut Level, center: Vec2) -> f32 {
        let is_near = |at: &Vec2| self.map.to_screen(*at).distance(center) < CAMERA_JUMP;
        let at = (self.player.iter().map(|drawn| drawn.0))
            .find(is_near)
            .unwrap_or_else(|| self.map.to_ground(center));
        let wanted = self.map.height(at);
        if level.center.distance(center) > CAMERA_JUMP {
            level.height = wanted;
        } else {
            let part = 1.0 - (-CAMERA_PULL * self.time.delta_secs()).exp();
            level.height += (wanted - level.height) * part;
        }
        level.center = center;
        level.height
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_large_screen_does_not_cost_more() {
        let small = canvas_for(UVec2::new(1280, 720), 0);
        assert_eq!((small.size, small.part), (UVec2::new(1280, 720), 1.0));
        let large = canvas_for(UVec2::new(3840, 2160), 0);
        assert!(large.size.as_vec2().element_product() <= MOST_PIXELS[0] * 1.01);
        assert!((large.size.x as f32 - 3840.0 * large.part).abs() <= 1.0);
    }

    #[test]
    fn a_slow_computer_draws_fewer_pixels() {
        assert!(!is_slow((3.0, 180)));
        assert!(is_slow((3.0, 100)));
        let screen = UVec2::new(2560, 1440);
        assert!(canvas_for(screen, 1).size.x < canvas_for(screen, 0).size.x);
    }

    #[test]
    fn models_look_where_the_rules_say() {
        for heading in [0.0_f32, 0.7, 2.0, -2.5] {
            let way = turned(heading) * Vec3::Z;
            let wanted = Vec2::from_angle(heading);
            assert!(Vec2::new(way.x, way.z).distance(wanted) < 1e-5);
        }
    }
}
