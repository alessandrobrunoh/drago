//! The clouds under the island in the sky: two wide sheets that the wind moves,
//! seen only beyond the edge of the ground.

use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    light::{NotShadowCaster, NotShadowReceiver},
    math::Affine2,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use crate::{
    config::MAP_SEED,
    online::LocalPlayer,
    render::{DrawSet, Drawn},
    state::AppState,
    world::{island::is_in_the_sky, random::cell},
};

/// Pixels on each side of the picture, and blobs of its widest layer.
const SIDE: u32 = 256;
const BLOBS: i32 = 4;
/// Metres covered by a sheet, and by one picture on it.
const WIDE: f32 = 120.0;
const PICTURE: f32 = 26.0;
/// Metres under the ground, opacity and metres per second of each sheet.
const SHEETS: [(f32, f32, f32); 2] = [(-14.0, 0.75, 0.25), (-8.0, 0.6, 0.55)];

/// How fast the wind moves a sheet.
#[derive(Component)]
struct Clouds(f32);

pub struct SkyPlugin;

impl Plugin for SkyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Playing), spawn)
            .add_systems(Update, blow.in_set(DrawSet::Effects));
    }
}

fn spawn(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let picture = images.add(picture());
    let sheet = meshes.add(Plane3d::default().mesh().size(WIDE, WIDE));
    for (depth, alpha, speed) in SHEETS {
        commands.spawn((
            Clouds(speed),
            Mesh3d(sheet.clone()),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::WHITE.with_alpha(alpha),
                base_color_texture: Some(picture.clone()),
                unlit: true,
                alpha_mode: AlphaMode::Blend,
                ..default()
            })),
            Transform::from_xyz(0.0, depth, 0.0),
            Visibility::Hidden,
            NotShadowCaster,
            NotShadowReceiver,
            DespawnOnExit(AppState::Playing),
        ));
    }
}

/// The sheets follow who looks, and their picture stays with the world.
fn blow(
    time: Res<Time>,
    player: Single<&Drawn, With<LocalPlayer>>,
    mut sheets: Query<(
        &Clouds,
        &MeshMaterial3d<StandardMaterial>,
        &mut Transform,
        &mut Visibility,
    )>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let is_seen = is_in_the_sky(player.0);
    for (clouds, material, mut place, mut visibility) in &mut sheets {
        visibility.set_if_neq(if is_seen {
            Visibility::Visible
        } else {
            Visibility::Hidden
        });
        if !is_seen {
            continue;
        }
        place.translation.x = player.0.x;
        place.translation.z = player.0.y;
        if let Some(mut material) = materials.get_mut(&material.0) {
            let wind = Vec2::new(-1.0, 0.6) * clouds.0 * time.elapsed_secs();
            let corner = (player.0 - WIDE / 2.0 + wind) / PICTURE;
            // Only the part of a whole picture counts, and small numbers are exact.
            material.uv_transform = Affine2::from_scale_angle_translation(
                Vec2::splat(WIDE / PICTURE),
                0.0,
                corner - corner.floor(),
            );
        }
    }
}

/// Soft clouds with a clear edge, that go on beyond the picture.
fn picture() -> Image {
    let mut data = Vec::with_capacity((SIDE * SIDE * 4) as usize);
    let thick = |at: Vec2| {
        let mut sum = 0.0;
        for (octave, strength) in [(1, 0.56), (2, 0.27), (4, 0.12), (8, 0.05)] {
            sum += strength * repeated(octave as u64, at, BLOBS * octave);
        }
        sum
    };
    for y in 0..SIDE {
        for x in 0..SIDE {
            let at = Vec2::new(x as f32, y as f32) / SIDE as f32;
            let here = thick(at);
            let alpha = ((here - 0.44) / 0.16).clamp(0.0, 1.0);
            // The side towards the sun has less cloud before it.
            let light = ((here - thick(at + Vec2::new(-0.02, 0.02))) * 9.0).clamp(-0.5, 0.5) + 0.5;
            let color = Vec3::new(0.62, 0.72, 0.9).lerp(Vec3::new(1.0, 0.98, 0.94), light);
            let pixel = color.extend(alpha * alpha * (3.0 - 2.0 * alpha));
            #[expect(clippy::cast_possible_truncation, reason = "from 0 to 255")]
            #[expect(clippy::cast_sign_loss, reason = "never below zero")]
            data.extend(pixel.to_array().map(|channel| (channel * 255.0) as u8));
        }
    }
    let size = Extent3d {
        width: SIDE,
        height: SIDE,
        depth_or_array_layers: 1,
    };
    let mut image = Image::new(
        size,
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        ..ImageSamplerDescriptor::linear()
    });
    image
}

/// Noise from 0 to 1 whose opposite sides meet.
pub(super) fn repeated(seed: u64, at: Vec2, blobs: i32) -> f32 {
    let at = at * blobs as f32;
    let corner = at.floor();
    let inside = at - corner;
    let soft = inside * inside * (Vec2::splat(3.0) - 2.0 * inside);
    let corner = corner.as_ivec2();
    let value = |x: i32, y: i32| {
        cell(
            MAP_SEED ^ 0x90 ^ seed,
            (corner.x + x).rem_euclid(blobs),
            (corner.y + y).rem_euclid(blobs),
        )
    };
    let low = value(0, 0).lerp(value(1, 0), soft.x);
    let high = value(0, 1).lerp(value(1, 1), soft.x);
    low.lerp(high, soft.y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sides_of_the_clouds_meet() {
        for step in 0..20 {
            let along = step as f32 / 20.0;
            let [left, right] = [0.0, 1.0].map(|x| repeated(1, Vec2::new(x, along), 4));
            assert!((left - right).abs() < 1e-4);
        }
    }
}
