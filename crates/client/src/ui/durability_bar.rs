//! The bar under an icon that shows how worn an item is.

use bevy::prelude::*;

use super::{GOLD, GREEN, INK, RED};
use crate::items::durability::{FULL, RUNE_BREAKS, WARNINGS};

/// Green, then yellow from the first warning, red where a rune breaks.
pub fn durability_color(durability: u16) -> Color {
    if durability < RUNE_BREAKS {
        RED
    } else if durability < WARNINGS[0] {
        GOLD
    } else {
        GREEN
    }
}

/// Along the bottom of the square that holds it.
pub fn durability_bar(durability: u16) -> impl Bundle {
    let filled = f32::from(durability) / f32::from(FULL) * 100.0;
    (
        Node {
            position_type: PositionType::Absolute,
            left: px(5),
            right: px(5),
            bottom: px(2),
            height: px(5),
            padding: px(1).all(),
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BackgroundColor(INK),
        Pickable::IGNORE,
        children![(
            Node {
                width: percent(filled),
                height: percent(100),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(durability_color(durability)),
            Pickable::IGNORE,
        )],
    )
}
