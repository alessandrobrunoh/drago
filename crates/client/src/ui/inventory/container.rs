//! Something with many slots beside the inventory, the vault or a sack. It
//! scrolls, and the item under the mouse is described over the other window, or
//! between the two sidebars.

use bevy::{picking::hover::HoverMap, prelude::*};

use super::{ItemSlot, sack::SackSlot};
use crate::{
    items::{
        inventory::{Inventory, Item},
        sack::AtSack,
        tabs::OpenTab,
        vault::AtVault,
    },
    online::LocalPlayer,
    render::atlas::Atlas,
    state::AppState,
    ui::{SIDEBAR_EDGE, SIDEBAR_WIDTH, item_card, window_place},
};

/// Rows that can be seen at once. The half one says that there are others.
pub(super) const ROWS: f32 = 5.5;
/// Slots that can be moved with the wheel. Built again, each list stays where
/// it was.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum SlotList {
    Bag,
    Vault,
    Sack,
}

/// Card of the item under the mouse.
#[derive(Component)]
pub(super) struct Tip;

type Looking = (
    &'static Inventory,
    Has<AtVault>,
    Option<&'static AtSack>,
    Option<&'static OpenTab>,
);

pub(super) fn describe(
    mut commands: Commands,
    atlas: Res<Atlas>,
    hovered: Res<HoverMap>,
    buttons: Res<ButtonInput<MouseButton>>,
    slots: Query<&ItemSlot>,
    sack_slots: Query<&SackSlot>,
    player: Single<Looking, With<LocalPlayer>>,
    // Whether the item is in the inventory.
    mut shown: Local<Option<(bool, Item)>>,
    drawn: Query<Entity, With<Tip>>,
) {
    let (inventory, is_at_vault, sack, open) = *player;
    // Whoever drags an item looks at where to put it.
    let is_reading = (is_at_vault || sack.is_some()) && !buttons.pressed(MouseButton::Left);
    let own = |entity| {
        let place = slots.get(entity).ok()?.0;
        let item = match open {
            Some(open) if place.is_in_tab() => inventory.get_beside(place, open),
            _ => inventory.get_beside(place, None),
        }?;
        Some((!place.needs_vault(), item))
    };
    let found = |entity| {
        let number = sack_slots.get(entity).ok()?.0;
        let kept = sack?.items.iter().find(|kept| kept.number == number)?;
        Some((false, kept.item))
    };
    let wanted = hovered
        .values()
        .flat_map(|entities| entities.keys())
        .find_map(|entity| own(*entity).or_else(|| found(*entity)))
        .filter(|_| is_reading);
    if *shown == wanted {
        return;
    }
    *shown = wanted;
    for entity in &drawn {
        commands.entity(entity).despawn();
    }
    let Some((is_in_inventory, item)) = wanted else {
        return;
    };
    let mut node = window_place();
    if is_at_vault {
        // Between the two sidebars.
        node.left = px(0);
        node.right = px(0);
        node.justify_content = JustifyContent::Center;
    } else if is_in_inventory {
        node.right = px(SIDEBAR_WIDTH + 22.0);
    } else {
        node.right = px(SIDEBAR_EDGE);
    }
    commands
        .spawn((
            Tip,
            node,
            Pickable::IGNORE,
            // Over the windows, under what is dragged.
            GlobalZIndex(7),
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|tip| item_card::draw(tip, &atlas, item, None));
}
