//! The pieces that choose how something is shown: a name, one of the eight
//! colors and an icon, with a preview of the result. Founding a guild and the
//! tabs of the vault use them.
//!
//! Nothing here keeps what was chosen: who draws the pieces attaches to each one
//! what a click does, and draws them again after it.

use bevy::prelude::*;

use super::{EDGE, GOLD, INK, SLOT, TAB_FILLS, TEXT, button, label, style::paper_text};
use crate::{
    items::catalog::ItemId,
    render::atlas::{Atlas, Sheet, item_icon},
};

/// The icons that can be chosen, two rows of eight.
pub const ICONS: [ItemId; 16] = [
    ItemId::RunicSabre,
    ItemId::RunicFlamberge,
    ItemId::RunicRecurve,
    ItemId::RunicLongbow,
    ItemId::RunicRod,
    ItemId::RunicCrook,
    ItemId::PlateHelmet,
    ItemId::LeatherJacket,
    ItemId::Horse,
    ItemId::Pickaxe,
    ItemId::LightWood,
    ItemId::EmberWood,
    ItemId::Granite,
    ItemId::Iron,
    ItemId::DragonScale,
    ItemId::FameElixir,
];

/// What a click on one of the pieces is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    /// The field of the name: the keyboard goes there.
    Name,
    Color(u8),
    Icon(ItemId),
}

/// What is on the screen now.
pub struct Look<'a> {
    pub name: &'a str,
    pub color: u8,
    pub icon: ItemId,
    /// Whether the keyboard is writing the name.
    pub is_writing: bool,
    /// What the icon is called here: "Stemma" for a guild, "Icona" for a tab.
    pub icon_title: &'a str,
}

/// Preview, name and colors in a row, and the icons under them.
pub fn draw(
    parent: &mut ChildSpawnerCommands,
    atlas: &Atlas,
    look: &Look,
    mut wire: impl FnMut(&mut EntityCommands, Pick),
) {
    parent
        .spawn((
            Node {
                column_gap: px(12),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|row| {
            tile(row, atlas, look.icon, look.color, 94.0, 72.0);
            row.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    flex_grow: 1.0,
                    min_width: px(0),
                    row_gap: px(4),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|column| {
                column.spawn(paper_text(atlas, "Nome", 18.0));
                let mut name = field(column, atlas, look.name, "", look.is_writing);
                wire(&mut name, Pick::Name);
                swatches(column, atlas, look.color, 28.0, |entity, color| {
                    wire(entity, Pick::Color(color));
                });
            });
        });
    parent.spawn(paper_text(atlas, look.icon_title, 18.0));
    icons(parent, atlas, look.icon, |cell, icon| {
        wire(cell, Pick::Icon(icon));
    });
}

/// The grid of the icons, the chosen one with a golden edge.
pub fn icons(
    parent: &mut ChildSpawnerCommands,
    atlas: &Atlas,
    chosen: ItemId,
    mut wire: impl FnMut(&mut EntityCommands, ItemId),
) {
    parent
        .spawn((
            Node {
                display: Display::Grid,
                grid_template_columns: RepeatedGridTrack::flex(8, 1.0),
                column_gap: px(4),
                row_gap: px(4),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|grid| {
            for icon in ICONS {
                let edge = if icon == chosen { GOLD } else { EDGE };
                let mut cell = grid.spawn((
                    Node {
                        height: px(44),
                        border: px(2).all(),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BorderColor::all(edge),
                ));
                cell.with_child(picture(atlas, icon, 36.0));
                button(&mut cell, SLOT);
                wire(&mut cell, icon);
            }
        });
}

/// The icon of an item at some size, that never takes the mouse.
pub fn picture(atlas: &Atlas, icon: ItemId, side: f32) -> impl Bundle {
    (
        Node {
            width: px(side),
            height: px(side),
            flex_shrink: 0.0,
            ..default()
        },
        atlas.picture(Sheet::Effects, item_icon(icon)),
        Pickable::IGNORE,
    )
}

/// A square of one of the colors with an icon on it: an emblem.
pub fn tile(
    parent: &mut ChildSpawnerCommands,
    atlas: &Atlas,
    icon: ItemId,
    color: u8,
    side: f32,
    icon_side: f32,
) {
    parent
        .spawn((
            Node {
                width: px(side),
                height: px(side),
                flex_shrink: 0.0,
                border: px(2).all(),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(fill(color)),
            BorderColor::all(INK),
            Pickable::IGNORE,
        ))
        .with_child(picture(atlas, icon, icon_side));
}

/// The color of a chip. A number out of range is the first one.
pub fn fill(color: u8) -> Color {
    TAB_FILLS
        .get(usize::from(color))
        .copied()
        .unwrap_or(TAB_FILLS[0])
}

/// The eight colors, the chosen one with a golden edge.
pub fn swatches(
    parent: &mut ChildSpawnerCommands,
    atlas: &Atlas,
    chosen: u8,
    side: f32,
    mut wire: impl FnMut(&mut EntityCommands, u8),
) {
    let _ = atlas;
    parent
        .spawn((
            Node {
                column_gap: px(4),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|row| {
            for (number, color) in (0..).zip(TAB_FILLS) {
                let edge = if number == chosen { GOLD } else { INK };
                let width = if number == chosen { 3 } else { 2 };
                let mut swatch = row.spawn((
                    Node {
                        width: px(side),
                        height: px(side),
                        border: px(width).all(),
                        ..default()
                    },
                    BorderColor::all(edge),
                ));
                button(&mut swatch, color);
                wire(&mut swatch, number);
            }
        });
}

/// Somewhere to write. The first child is the text, followed by a cursor while
/// the keyboard is here; see [`written`].
pub fn field<'a>(
    parent: &'a mut ChildSpawnerCommands,
    atlas: &Atlas,
    text: &str,
    placeholder: &str,
    is_writing: bool,
) -> EntityCommands<'a> {
    let (shown, color) = written(text, placeholder, is_writing);
    let edge = if is_writing { GOLD } else { EDGE };
    let mut field = parent.spawn((
        Node {
            height: px(34),
            flex_shrink: 0.0,
            min_width: px(0),
            border: px(2).all(),
            padding: px(8).horizontal(),
            align_items: AlignItems::Center,
            // The end of a long text is where one is writing.
            justify_content: if is_writing && text.chars().count() > 28 {
                JustifyContent::FlexEnd
            } else {
                JustifyContent::FlexStart
            },
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(SLOT),
        BorderColor::all(edge),
    ));
    field.with_child((label(atlas, shown, 20.0, color), TextLayout::no_wrap()));
    field
}

/// What a field shows, and in which color.
pub fn written(text: &str, placeholder: &str, is_writing: bool) -> (String, Color) {
    match (is_writing, text.is_empty()) {
        (true, _) => (format!("{text}_"), TEXT),
        (false, true) => (placeholder.to_owned(), super::MUTED),
        (false, false) => (text.to_owned(), TEXT),
    }
}
