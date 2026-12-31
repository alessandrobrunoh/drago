//! How kilos are written and drawn: in the tabs of the vault, under the bag, in
//! the card of an item and by the effects of who carries too much.

use bevy::prelude::*;

use super::{INK, RED, SLOT, TAB_COLORS, TAB_FILLS, number_text};
use crate::{
    items::inventory::{Inventory, burden, carry_limit},
    mounts::Riding,
    render::atlas::Atlas,
    settings::Theme,
};

/// What a player carries against what slows them down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Load {
    pub weight: f32,
    pub limit: f32,
    pub is_riding: bool,
}

impl Load {
    pub fn of(inventory: &Inventory, riding: Option<&Riding>) -> Self {
        Self {
            weight: inventory.carried_weight(),
            // The animal carries more than who walks.
            limit: carry_limit(riding.map(|riding| riding.animal)),
            is_riding: riding.is_some(),
        }
    }

    pub fn is_over(self) -> bool {
        self.lost() > 0
    }

    /// Hundredths of the speed that the weight takes away.
    pub fn lost(self) -> u32 {
        ((1.0 - burden(self.weight, self.limit)) * 100.0).round() as u32
    }

    /// "142 / 100 kg".
    pub fn text(self) -> String {
        of_text(self.weight, self.limit)
    }
}

/// "1.000", or "12,5" when there is a half.
pub fn kg_text(kg: f32) -> String {
    let tenths = (f64::from(kg.max(0.0)) * 10.0).round() as u64;
    match tenths % 10 {
        0 => number_text(tenths / 10),
        rest => format!("{},{rest}", number_text(tenths / 10)),
    }
}

/// "310 / 1.000 kg".
pub fn of_text(weight: f32, limit: f32) -> String {
    format!("{} / {} kg", kg_text(weight), kg_text(limit))
}

/// Red words that can be read on the paper of each theme.
pub(super) fn red_text(
    atlas: &Atlas,
    text: impl Into<String>,
    size: f32,
    theme: Theme,
) -> impl Bundle {
    let color = match theme {
        Theme::Leather => Color::srgb_u8(196, 28, 58),
        Theme::Iron => TAB_COLORS[1],
    };
    (
        Text::new(text),
        atlas.interface_font(size),
        TextColor(color),
        Pickable::IGNORE,
    )
}

/// A bar as full as `share` says, gold while there is room and then red.
pub(super) fn meter(parent: &mut ChildSpawnerCommands, share: f32, is_over: bool) {
    let color = if is_over { RED } else { TAB_FILLS[3] };
    parent
        .spawn((
            Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                height: px(12),
                border: px(2).all(),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(SLOT),
            BorderColor::all(INK),
            Pickable::IGNORE,
        ))
        .with_child((
            Node {
                width: percent(share.clamp(0.0, 1.0) * 100.0),
                height: percent(100),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(color),
            Pickable::IGNORE,
        ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kilos_are_written_as_in_italian() {
        assert_eq!(kg_text(7.0), "7");
        assert_eq!(kg_text(49.5), "49,5");
        assert_eq!(kg_text(1000.0), "1.000");
        assert_eq!(of_text(142.0, 100.0), "142 / 100 kg");
    }
}
