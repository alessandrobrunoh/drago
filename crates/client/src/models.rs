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
    render::render_resource::TextureFormat,
};

/// Pictures made smaller in one frame: more would stop the game while it loads.
const PER_FRAME: usize = 2;
/// Frames that Bevy needs to filter a sky, its shaders included.
const SKY_FRAMES: u32 = 120;

pub struct ModelsPlugin;

impl Plugin for ModelsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Waiting>()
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
        let is_model = assets
            .get_path(*id)
            .is_some_and(|path| path.path().starts_with("models"));
        if is_model {
            waiting.0.push_back(*id);
        }
    }
}

fn shrink_pictures(mut waiting: ResMut<Waiting>, mut images: ResMut<Assets<Image>>) {
    for _ in 0..PER_FRAME {
        let Some(id) = waiting.0.pop_front() else {
            return;
        };
        if let Some(mut image) = images.get_mut(id) {
            add_mipmaps(&mut image);
        }
    }
}

/// Adds every smaller copy of the picture, down to one pixel. Only for pictures
/// with four bytes in a pixel.
fn add_mipmaps(image: &mut Image) {
    let is_plain = matches!(
        image.texture_descriptor.format,
        TextureFormat::Rgba8Unorm | TextureFormat::Rgba8UnormSrgb
    );
    if !is_plain || image.texture_descriptor.mip_level_count > 1 {
        return;
    }
    let (mut width, mut height) = (image.width() as usize, image.height() as usize);
    let Some(data) = &mut image.data else {
        return;
    };
    let mut start = 0;
    let mut levels = 1;
    while width > 1 || height > 1 {
        let next = halved(&data[start..], width, height);
        start = data.len();
        data.extend_from_slice(&next);
        (width, height) = ((width / 2).max(1), (height / 2).max(1));
        levels += 1;
    }
    image.texture_descriptor.mip_level_count = levels;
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
    use bevy::render::render_resource::{Extent3d, TextureDimension};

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
