//! The colour of the border of each rarity.

use bevy::prelude::*;

use super::GOLD;
use crate::items::rarity::Rarity;

pub fn rarity_color(rarity: Rarity) -> Color {
    match rarity {
        Rarity::Normal => Color::srgb_u8(150, 150, 162),
        Rarity::Good => Color::srgb_u8(82, 176, 72),
        Rarity::Outstanding => Color::srgb_u8(72, 140, 232),
        Rarity::Excellent => Color::srgb_u8(172, 92, 220),
        Rarity::Masterpiece => GOLD,
    }
}
