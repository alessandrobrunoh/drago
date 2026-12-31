//! The world in three dimensions. One tile is one metre, `x` and `z` are the
//! ground of the rules and `y` goes up.
//!
//! Its camera sees exactly what the flat one sees: [`Map::to_screen`] tells where
//! a point of the ground appears for both. So names, bars and the mouse, which
//! live in the flat world over this one, need to know nothing about it.

pub mod effects;
pub mod ground;
pub mod objects;
pub mod paint;
pub mod people;
pub mod props;
pub mod relief;
mod sky;

use std::f32::consts::FRAC_1_SQRT_2;

use bevy::{
    camera::{Exposure, Hdr, RenderTarget},
    core_pipeline::tonemapping::Tonemapping,
    ecs::system::SystemParam,
    light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap, GeneratedEnvironmentMapLight},
    post_process::bloom::Bloom,
    prelude::*,
};

use super::DrawSet;
use crate::{
    models::{self, ModelsPlugin},
    world::{
        grid::Map,
        iso::{STEP_HEIGHT, TILE_HEIGHT, TILE_WIDTH, to_ground},
    },
};

/// Pixels of the flat world for a metre that lies across the view.
pub const PIXELS: f32 = TILE_WIDTH * FRAC_1_SQRT_2;
/// Metres from the camera to the ground in the middle of the screen: enough to
/// never cut a tree. Nothing looks smaller because of it.
const DISTANCE: f32 = 40.0;

/// Sine of the angle between the view and the ground, and its cosine.
fn tilt() -> (f32, f32) {
    let sine = TILE_HEIGHT / TILE_WIDTH;
    (sine, (1.0 - sine * sine).sqrt())
}

/// Metres between two heights of the ground.
pub fn step() -> f32 {
    STEP_HEIGHT / (PIXELS * tilt().1)
}

/// Pixels of the flat world for a metre that stands on the ground.
pub fn pixels_of_height() -> f32 {
    PIXELS * tilt().1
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
    let (sine, cosine) = tilt();
    Vec3::new(-cosine * FRAC_1_SQRT_2, -sine, -cosine * FRAC_1_SQRT_2)
}

/// The camera that draws the scene, under the flat one.
#[derive(Component)]
pub struct SceneCamera;

/// Whether all that was asked for is there, to be seen.
#[derive(SystemParam)]
pub struct Curtain<'w> {
    library: Res<'w, props::Library>,
    wardrobe: Option<Res<'w, people::Wardrobe>>,
    painted: Option<Res<'w, ground::Painted>>,
    pictures: Res<'w, models::Waiting>,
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
            ModelsPlugin,
            paint::PaintPlugin,
            ground::GroundScenePlugin,
            props::PropsPlugin,
            objects::ObjectsPlugin,
            people::PeoplePlugin,
            sky::SkyPlugin,
            effects::SceneEffectsPlugin,
        ))
        .insert_resource(DirectionalLightShadowMap { size: 2048 })
        .add_systems(Startup, light_up)
        .add_systems(
            Update,
            follow_flat_camera
                .in_set(DrawSet::Place)
                .after(super::follow_player),
        );
    }
}

fn light_up(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    commands.spawn((
        SceneCamera,
        Camera3d::default(),
        Camera {
            order: -1,
            ..default()
        },
        Hdr,
        Msaa::Off,
        Projection::from(OrthographicProjection {
            near: 0.0,
            far: DISTANCE * 2.0,
            scale: 1.0 / PIXELS,
            ..OrthographicProjection::default_3d()
        }),
        Transform::default(),
        Exposure { ev100: 9.7 },
        Tonemapping::KhronosPbrNeutral,
        Bloom {
            intensity: 0.12,
            ..Bloom::NATURAL
        },
        GeneratedEnvironmentMapLight {
            environment_map: images.add(models::sky()),
            intensity: 900.0,
            ..default()
        },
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
        // All that is seen is about as far from the camera: one map is enough.
        CascadeShadowConfigBuilder {
            num_cascades: 1,
            minimum_distance: DISTANCE - 22.0,
            maximum_distance: DISTANCE + 16.0,
            ..default()
        }
        .build(),
        Transform::from_translation(sun).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

type FlatCamera = (
    &'static Transform,
    &'static Projection,
    &'static RenderTarget,
);

/// The same middle, the same zoom and the same window of the flat camera.
fn follow_flat_camera(
    flat: Single<FlatCamera, (With<Camera2d>, Without<SceneCamera>)>,
    scene: Single<(&mut Transform, &mut Projection, &mut RenderTarget), With<SceneCamera>>,
) {
    let (from, seen, window) = flat.into_inner();
    let (mut place, mut projection, mut target) = scene.into_inner();
    let ground = to_ground(from.translation.truncate());
    let middle = Vec3::new(ground.x, 0.0, ground.y);
    let way = view_direction();
    place.set_if_neq(Transform::from_translation(middle - way * DISTANCE).looking_to(way, Vec3::Y));
    if let (Projection::Orthographic(flat), Projection::Orthographic(scene)) = (seen, &*projection)
    {
        let scale = flat.scale / PIXELS;
        if scene.scale != scale
            && let Projection::Orthographic(scene) = &mut *projection
        {
            scene.scale = scale;
        }
    }
    // The examples draw on a picture.
    let is_same = match (window, &*target) {
        (RenderTarget::Image(a), RenderTarget::Image(b)) => a.handle == b.handle,
        (RenderTarget::Image(_), _) | (_, RenderTarget::Image(_)) => false,
        _ => true,
    };
    if !is_same {
        *target = window.clone();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::iso;

    #[test]
    fn both_cameras_see_a_point_in_the_same_place() {
        let way = view_direction();
        let place = Transform::default().looking_to(way, Vec3::Y);
        for (ground, height) in [
            (Vec2::new(3.0, 1.0), 0.0),
            (Vec2::new(-2.0, 7.5), 2.0),
            (Vec2::new(4.0, 4.0), 5.0),
        ] {
            let point = Vec3::new(ground.x, height * step(), ground.y);
            let seen = place.rotation.inverse() * point * PIXELS;
            let flat = iso::to_screen(ground) + Vec2::Y * height * STEP_HEIGHT;
            assert!(seen.truncate().distance(flat) < 1e-3, "{seen} {flat}");
        }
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
