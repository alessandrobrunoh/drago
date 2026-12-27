//! The images of the game and the rectangles that cut them into frames.

use bevy::{asset::RenderAssetUsages, image::ImageLoaderSettings, prelude::*, sprite::Anchor};

use super::frames;
pub use super::frames::{item_icon, spell_icon, status_icon};
use crate::items::catalog::{ItemId, Rune, Slot};

/// A picture inside one of the images. The anchor is the pixel, counted from
/// the top left corner of the picture, that goes on the drawn position.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame {
    pub x: u16,
    pub y: u16,
    pub w: u16,
    pub h: u16,
    pub ax: i16,
    pub ay: i16,
}

impl Frame {
    pub fn size(&self) -> Vec2 {
        Vec2::new(self.w.into(), self.h.into())
    }

    /// Part of the image, in pixels.
    pub fn rect(&self) -> Rect {
        let min = Vec2::new(self.x.into(), self.y.into());
        Rect::from_corners(min, min + self.size())
    }

    /// Anchor for Bevy, relative to the size and with the Y axis pointing up.
    pub fn anchor(&self, flip_x: bool) -> Anchor {
        let size = self.size();
        let x = f32::from(self.ax) / size.x - 0.5;
        let y = 0.5 - f32::from(self.ay) / size.y;
        Anchor(Vec2::new(if flip_x { -x } else { x }, y))
    }

    /// Area covered when drawn at a position.
    pub fn bounds(&self, at: Vec2) -> Rect {
        let top_left = at + Vec2::new(-f32::from(self.ax), f32::from(self.ay));
        Rect::from_corners(top_left, top_left + self.size() * Vec2::new(1.0, -1.0))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sheet {
    Characters,
    Dragon,
    Environment,
    Effects,
    Mounts,
    Dungeons,
    Weapons,
    Leather,
    Iron,
    Runes,
}

/// Handles shared by the world and the interface.
#[derive(Resource)]
pub struct Atlas {
    sheets: [Handle<Image>; 10],
    font: Handle<Font>,
    body: Handle<Font>,
    figures: Handle<Font>,
}

impl FromWorld for Atlas {
    fn from_world(world: &mut World) -> Self {
        let assets = world.resource::<AssetServer>();
        // Only the copy for the graphics card is kept.
        let load = |name: &str| {
            assets
                .load_builder()
                .with_settings(|settings: &mut ImageLoaderSettings| {
                    settings.asset_usage = RenderAssetUsages::RENDER_WORLD;
                })
                .load(format!("atlas/{name}.png"))
        };
        Self {
            sheets: [
                load("characters"),
                load("dragon"),
                load("environment"),
                load("effects"),
                load("mounts"),
                load("dungeons"),
                load("weapons"),
                load("leather"),
                load("iron"),
                load("runes"),
            ],
            font: assets.load("fonts/Jersey10-Regular.ttf"),
            body: assets.load("fonts/Jersey15-Regular.ttf"),
            figures: assets.load("fonts/Jersey20-Regular.ttf"),
        }
    }
}

/// Sigil used in the inventory, HUD and rune-backed spell effects.
pub fn rune_icon(rune: Rune) -> &'static Frame {
    const ICONS: [Frame; 3] = [
        Frame {
            x: 1,
            y: 1,
            w: 18,
            h: 18,
            ax: 9,
            ay: 9,
        },
        Frame {
            x: 20,
            y: 1,
            w: 18,
            h: 18,
            ax: 9,
            ay: 9,
        },
        Frame {
            x: 39,
            y: 1,
            w: 18,
            h: 18,
            ax: 9,
            ay: 9,
        },
    ];
    match rune {
        Rune::Fire => &ICONS[0],
        Rune::Stone => &ICONS[1],
        Rune::Holy => &ICONS[2],
    }
}

/// Palette used by rune borders and particles; the glyph itself is in the atlas.
pub fn rune_color(rune: Rune) -> Color {
    match rune {
        Rune::Fire => Color::srgb_u8(255, 121, 38),
        Rune::Stone => Color::srgb_u8(201, 106, 64),
        Rune::Holy => Color::srgb_u8(255, 218, 56),
    }
}

impl Atlas {
    pub fn image(&self, sheet: Sheet) -> Handle<Image> {
        self.sheets[sheet as usize].clone()
    }

    pub fn sprite(&self, sheet: Sheet, frame: &Frame) -> (Sprite, Anchor) {
        let sprite = Sprite {
            image: self.image(sheet),
            rect: Some(frame.rect()),
            ..default()
        };
        (sprite, frame.anchor(false))
    }

    /// A picture for the interface. Its size is set by the node.
    pub fn picture(&self, sheet: Sheet, frame: &Frame) -> ImageNode {
        ImageNode {
            image: self.image(sheet),
            rect: Some(frame.rect()),
            image_mode: NodeImageMode::Stretch,
            ..default()
        }
    }

    pub fn interface_font(&self, size: f32) -> TextFont {
        if size >= 26. {
            return self.font(size);
        }
        TextFont {
            font: if size <= 18. {
                &self.figures
            } else {
                &self.body
            }
            .clone()
            .into(),
            font_size: FontSize::Px(size),
            ..default()
        }
    }

    pub fn font(&self, size: f32) -> TextFont {
        TextFont {
            font: self.font.clone().into(),
            font_size: FontSize::Px(size),
            ..default()
        }
    }

    /// Child of a text of the world, one art pixel to the bottom right. The
    /// shadow made by Bevy has the same depth as its text and may cover it.
    pub fn text_shadow(&self, text: String, size: f32, zoom: f32) -> impl Bundle {
        (
            Text2d::new(text),
            self.font(size / zoom),
            TextColor(Color::srgba(0.08, 0.05, 0.12, 0.9)),
            Transform::from_translation(Vec3::new(1.0, -1.0, -0.002) / zoom),
        )
    }
}

/// Stops the build if a weapon or a tool has no picture in the hand of who holds
/// it, or an animal none under who rides it.
const _: () = {
    let mut index = 0;
    while index < ItemId::ALL.len() {
        let item = ItemId::ALL[index];
        let is_held = matches!(item.def().slot, Some(Slot::Weapon | Slot::Tool));
        assert!(
            !is_held || frames::weapon(item).is_some(),
            "a weapon or a tool is missing from `WEAPONS` in tools/atlas"
        );
        assert!(
            !matches!(item.def().slot, Some(Slot::Mount)) || frames::mount(item).is_some(),
            "a mount is missing from `MOUNTS` in tools/atlas"
        );
        index += 1;
    }
};

/// Takes the frames of a sprite from another image. To call before [`set_frame`].
pub fn set_sheet(sprite: &mut Mut<Sprite>, atlas: &Atlas, sheet: Sheet) {
    if sprite.image != atlas.sheets[sheet as usize] {
        sprite.image = atlas.image(sheet);
        // A place in the old image means nothing in the new one.
        sprite.rect = None;
    }
}

/// Shows another frame on an existing sprite. A sprite marked as changed gets a
/// new material, so it must happen only when it is true.
pub fn set_frame(sprite: &mut Mut<Sprite>, anchor: &mut Mut<Anchor>, frame: &Frame, flip_x: bool) {
    let rect = Some(frame.rect());
    if sprite.rect != rect || sprite.flip_x != flip_x {
        sprite.rect = rect;
        sprite.flip_x = flip_x;
        **anchor = frame.anchor(flip_x);
    }
}

/// Changes the color of a sprite, only if it is another one.
pub fn set_color(sprite: &mut Mut<Sprite>, color: Color) {
    if sprite.color != color {
        sprite.color = color;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: Frame = Frame {
        x: 10,
        y: 20,
        w: 20,
        h: 40,
        ax: 5,
        ay: 38,
    };

    #[test]
    fn anchor_is_the_drawn_position() {
        // Five pixels from the left and two from the bottom.
        let Anchor(anchor) = FRAME.anchor(false);
        assert!((anchor - Vec2::new(-0.25, -0.45)).length() < 1e-6);
        let Anchor(flipped) = FRAME.anchor(true);
        assert!((flipped - Vec2::new(0.25, -0.45)).length() < 1e-6);
    }

    #[test]
    fn bounds_surround_the_position() {
        let bounds = FRAME.bounds(Vec2::new(100.0, 100.0));
        assert_eq!(bounds.min, Vec2::new(95.0, 98.0));
        assert_eq!(bounds.max, Vec2::new(115.0, 138.0));
    }
}
