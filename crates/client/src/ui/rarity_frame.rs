//! The border that tells the rarity of an item, inside its square.

use bevy::prelude::*;

use super::rarity_color::rarity_color;
use crate::items::rarity::Rarity;

/// A single line, or for a Masterpiece a double one with a stud on each corner.
pub fn rarity_frame(square: &mut EntityCommands, rarity: Rarity) {
    let color = rarity_color(rarity);
    square.with_child(line(px(0), color));
    if rarity != Rarity::Masterpiece {
        return;
    }
    square.with_child(line(px(4), color));
    for (left, top) in [(true, true), (true, false), (false, true), (false, false)] {
        let near = |is_near: bool| if is_near { px(0) } else { Val::Auto };
        square.with_child((
            Node {
                position_type: PositionType::Absolute,
                left: near(left),
                right: near(!left),
                top: near(top),
                bottom: near(!top),
                width: px(7),
                height: px(7),
                ..default()
            },
            BackgroundColor(color),
            Pickable::IGNORE,
        ));
    }
}

fn line(inset: Val, color: Color) -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            left: inset,
            right: inset,
            top: inset,
            bottom: inset,
            border: px(2).all(),
            ..default()
        },
        BorderColor::all(color),
        Pickable::IGNORE,
    )
}
