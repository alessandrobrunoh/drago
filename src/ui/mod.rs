//! Interface: starting screen, combat information and inventory. Sizes are
//! designed for a window of 1280x720 and scaled by `render::fit_window`.

use bevy::prelude::*;

pub mod battle;
pub mod chat;
pub mod hud;
pub mod inventory;
pub mod login;
pub mod menu;
pub mod minimap;
pub mod party;
pub mod scoreboard;

use crate::render::atlas::Atlas;

pub const INK: Color = Color::srgb_u8(24, 20, 37);
pub const PANEL: Color = Color::srgb(0.105, 0.09, 0.165);
pub const SLOT: Color = Color::srgb_u8(44, 38, 62);
pub const EDGE: Color = Color::srgb_u8(110, 84, 66);
pub const GOLD: Color = Color::srgb_u8(254, 188, 72);
pub const TEXT: Color = Color::srgb_u8(240, 226, 200);
pub const MUTED: Color = Color::srgb_u8(170, 155, 160);
pub const RED: Color = Color::srgb_u8(214, 48, 58);
pub const GREEN: Color = Color::srgb_u8(82, 176, 72);
pub const BUFF: Color = Color::srgb_u8(140, 215, 255);
pub const DEBUFF: Color = Color::srgb_u8(222, 150, 255);

/// Side of an icon: its 24 pixels at twice their size.
pub const ICON: f32 = 48.0;

pub struct InterfacePlugin;

impl Plugin for InterfacePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            menu::MenuPlugin,
            login::LoginPlugin,
            hud::HudPlugin,
            inventory::InventoryPlugin,
            chat::ChatPlugin,
            party::PartyPlugin,
            battle::BattleInterfacePlugin,
            scoreboard::ScoreboardPlugin,
            minimap::MinimapPlugin,
        ));
    }
}

/// Text that never gets in the way of the mouse.
pub fn label(atlas: &Atlas, text: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(text),
        atlas.font(size),
        TextColor(color),
        TextShadow {
            offset: Vec2::splat(2.0),
            color: INK,
        },
        Pickable::IGNORE,
    )
}

/// Frame around a group of controls.
pub fn panel(node: Node) -> impl Bundle {
    (
        Node {
            border: px(2).all(),
            padding: px(14).all(),
            flex_direction: FlexDirection::Column,
            row_gap: px(8),
            ..node
        },
        BackgroundColor(PANEL),
        BorderColor::all(EDGE),
    )
}

/// Something to click, as large as what is put inside.
pub fn button_frame(color: Color) -> impl Bundle {
    (
        Node {
            border: px(2).all(),
            padding: UiRect::axes(px(12), px(2)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(color),
        BorderColor::all(EDGE),
    )
}

pub fn button(atlas: &Atlas, text: &str, color: Color) -> impl Bundle {
    (
        button_frame(color),
        children![label(atlas, text, 20.0, TEXT)],
    )
}

/// Changes a text only when needed, to avoid laying it out again.
pub fn set_text(text: &mut Mut<Text>, value: String) {
    if text.0 != value {
        text.0 = value;
    }
}

pub fn shown(is_shown: bool) -> Visibility {
    if is_shown {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}
