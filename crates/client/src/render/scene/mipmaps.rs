//! Smaller copies (mipmaps) of the pictures of the ground and of the icons: without them the video
//! card reads far too much and the pixels tremble. A PNG has no place for them:
//! they are made here.

use std::collections::VecDeque;

use bevy::{asset::RenderAssetUsages, prelude::*, render::render_resource::TextureFormat};

pub struct MipmapsPlugin;

impl Plugin for MipmapsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Waiting>()
            .add_systems(Update, (find_pictures, shrink_pictures).chain());
    }
}

/// The pictures of the interface that are drawn at any size.
const ROUND: [&str; 3] = ["atlas/icons.png", "atlas/runes.png", "atlas/portraits.png"];

/// Pictures that have no smaller copies yet.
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
        if let AssetEvent::Added { id } = event
            && let Some(path) = assets.get_path(*id)
            && (path.path().starts_with("ground")
                || ROUND.contains(&path.path().to_string_lossy().as_ref()))
        {
            waiting.0.push_back(*id);
        }
    }
}

fn shrink_pictures(mut waiting: ResMut<Waiting>, mut images: ResMut<Assets<Image>>) {
    // One in a frame: more would stop the game while it loads.
    if let Some(mut image) = waiting.0.pop_front().and_then(|id| images.get_mut(id)) {
        add_mipmaps(&mut image);
    }
}

/// Adds every smaller copy of the picture, down to one pixel, or of each picture
/// of a pile. Only for pictures with four bytes in a pixel.
pub fn add_mipmaps(image: &mut Image) {
    let is_plain = image.texture_descriptor.mip_level_count == 1
        && matches!(
            image.texture_descriptor.format,
            TextureFormat::Rgba8Unorm | TextureFormat::Rgba8UnormSrgb
        );
    if !is_plain {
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

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::render::render_resource::{Extent3d, TextureDimension};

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
