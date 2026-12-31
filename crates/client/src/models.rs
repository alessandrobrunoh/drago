//! What the 3D models of `assets/models` need to be drawn well and fast.
//!
//! Their pictures are large, and a character in a battle is as tall as a finger:
//! without smaller copies (mipmaps) the video card reads far too much and the
//! pixels tremble. A GLB has no place for the copies: they are made here.

use std::collections::VecDeque;

use bevy::{
    asset::RenderAssetUsages,
    light::{EnvironmentMapLight, GeneratedEnvironmentMapLight},
    prelude::*,
    render::render_resource::{
        Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension,
    },
};

/// Pictures made smaller in one frame: more would stop the game while it loads.
const PER_FRAME: usize = 2;
/// Frames that Bevy needs to filter a sky, its shaders included.
const SKY_FRAMES: u32 = 120;

pub struct ModelsPlugin;

impl Plugin for ModelsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Finest>()
            .init_resource::<Waiting>()
            .add_systems(Update, (find_pictures, shrink_pictures).chain())
            .add_systems(Update, (choose_skins, keep_sky));
    }
}

/// On the root of a model that is seen from near: it wears the skin with all the
/// triangles. The others wear the light one, that every file has too.
#[derive(Component, Default)]
pub struct Closeup;

/// Hides the skin that is not needed, as soon as a model is there.
fn choose_skins(
    mut commands: Commands,
    skins: Query<(Entity, &Name, &ChildOf), Added<Name>>,
    names: Query<&Name>,
    children: Query<&Children>,
    parents: Query<&ChildOf>,
    close: Query<(), With<Closeup>>,
) {
    for (far, name, parent) in &skins {
        let Some(near_name) = name.strip_suffix("-far") else {
            continue;
        };
        let Ok(siblings) = children.get(parent.parent()) else {
            continue;
        };
        let near = siblings.iter().find(|&other| {
            names
                .get(other)
                .is_ok_and(|name| name.as_str() == near_name)
        });
        let Some(near) = near else {
            continue;
        };
        let is_close = parents.iter_ancestors(far).any(|root| close.contains(root));
        let hidden = if is_close { far } else { near };
        commands.entity(hidden).insert(Visibility::Hidden);
    }
}

/// Pictures of the models that have no smaller copies yet.
#[derive(Resource, Default)]
pub struct Waiting(VecDeque<AssetId<Image>>);

impl Waiting {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

fn find_pictures(
    mut events: MessageReader<AssetEvent<Image>>,
    assets: Res<AssetServer>,
    mut waiting: ResMut<Waiting>,
) {
    for event in events.read() {
        let AssetEvent::Added { id } = event else {
            continue;
        };
        let is_model = assets.get_path(*id).is_some_and(|path| {
            path.path().starts_with("models") || path.path().starts_with("ground")
        });
        if is_model {
            waiting.0.push_back(*id);
        }
    }
}

/// Pixels on a side of the largest picture that is kept. The files have larger
/// ones, for who looks from near: in a battle they would only fill the memory of
/// the video card.
#[derive(Resource)]
pub struct Finest(pub u32);

impl Default for Finest {
    fn default() -> Self {
        Self(1024)
    }
}

fn shrink_pictures(
    finest: Res<Finest>,
    mut waiting: ResMut<Waiting>,
    mut images: ResMut<Assets<Image>>,
) {
    for _ in 0..PER_FRAME {
        let Some(id) = waiting.0.pop_front() else {
            return;
        };
        if let Some(mut image) = images.get_mut(id) {
            while image.width() > finest.0 && halve(&mut image) {}
            add_mipmaps(&mut image);
        }
    }
}

fn is_plain(image: &Image) -> bool {
    let format = image.texture_descriptor.format;
    image.texture_descriptor.mip_level_count == 1
        && matches!(
            format,
            TextureFormat::Rgba8Unorm | TextureFormat::Rgba8UnormSrgb
        )
}

/// Makes a single picture half as large. Says whether it could.
fn halve(image: &mut Image) -> bool {
    let (width, height) = (image.width(), image.height());
    if !is_plain(image) || image.texture_descriptor.size.depth_or_array_layers > 1 {
        return false;
    }
    let Some(data) = &mut image.data else {
        return false;
    };
    *data = halved(data, width as usize, height as usize);
    image.texture_descriptor.size.width = (width / 2).max(1);
    image.texture_descriptor.size.height = (height / 2).max(1);
    true
}

/// Adds every smaller copy of the picture, down to one pixel, or of each picture
/// of a pile. Only for pictures with four bytes in a pixel.
pub(crate) fn add_mipmaps(image: &mut Image) {
    if !is_plain(image) {
        return;
    }
    let (width, height) = (image.width() as usize, image.height() as usize);
    let Some(data) = &mut image.data else {
        return;
    };
    // Each picture of a pile is followed by its own copies.
    let mut all = Vec::with_capacity(data.len() * 4 / 3 + 64);
    for layer in data.chunks_exact(width * height * 4) {
        let mut start = all.len();
        all.extend_from_slice(layer);
        let (mut width, mut height) = (width, height);
        while width > 1 || height > 1 {
            let next = halved(&all[start..], width, height);
            start = all.len();
            all.extend_from_slice(&next);
            (width, height) = ((width / 2).max(1), (height / 2).max(1));
        }
    }
    *data = all;
    image.texture_descriptor.mip_level_count = width.max(height).ilog2() + 1;
    // The video card has it: no need for a second one.
    image.asset_usage = RenderAssetUsages::RENDER_WORLD;
}

/// Each pixel is the middle of four.
fn halved(pixels: &[u8], width: usize, height: usize) -> Vec<u8> {
    let (columns, rows) = ((width / 2).max(1), (height / 2).max(1));
    let mut small = Vec::with_capacity(columns * rows * 4);
    let row_bytes = width * 4;
    for y in 0..rows {
        let top = &pixels[y * 2 * row_bytes..][..row_bytes];
        let bottom = &pixels[(y * 2 + 1).min(height - 1) * row_bytes..][..row_bytes];
        for x in 0..columns {
            let left = x * 8;
            let right = if width > 1 { left + 4 } else { left };
            for channel in 0..4 {
                let sum = u16::from(top[left + channel])
                    + u16::from(top[right + channel])
                    + u16::from(bottom[left + channel])
                    + u16::from(bottom[right + channel]);
                #[expect(clippy::cast_possible_truncation, reason = "a quarter of four bytes")]
                small.push(((sum + 2) / 4) as u8);
            }
        }
    }
    small
}

/// A sky to be mirrored by the metal: a sun on one side, a cold light behind,
/// brown ground below.
pub fn sky() -> Image {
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

/// Bevy filters the sky again at every frame, for scenes that change: it can
/// cost more than all the rest. Once is enough, and the light that was made stays.
fn keep_sky(
    mut commands: Commands,
    skies: Query<
        Entity,
        (
            With<GeneratedEnvironmentMapLight>,
            With<EnvironmentMapLight>,
        ),
    >,
    mut frames: Local<u32>,
) {
    for camera in &skies {
        *frames += 1;
        if *frames >= SKY_FRAMES {
            *frames = 0;
            commands
                .entity(camera)
                .remove::<GeneratedEnvironmentMapLight>();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_gets_all_its_smaller_copies() {
        let size = Extent3d {
            width: 4,
            height: 2,
            depth_or_array_layers: 1,
        };
        // Left half black, right half white.
        let row = [[0_u8; 8], [255; 8]].concat();
        let mut image = Image::new(
            size,
            TextureDimension::D2,
            [row.clone(), row].concat(),
            TextureFormat::Rgba8Unorm,
            RenderAssetUsages::default(),
        );
        add_mipmaps(&mut image);
        assert_eq!(image.texture_descriptor.mip_level_count, 3);
        let data = image.data.expect("the pixels are still there");
        assert_eq!(data.len(), (8 + 2 + 1) * 4);
        assert_eq!(data[32..40], [0, 0, 0, 0, 255, 255, 255, 255]);
        assert_eq!(data[40..], [128; 4]);
    }
}
