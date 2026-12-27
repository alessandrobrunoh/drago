//! Something with many slots beside the inventory. It scrolls, and the item under
//! the mouse is described over the other window: there is no room for the card
//! between the two.

use bevy::{picking::hover::HoverMap, prelude::*};

use super::{
    ItemSlot,
    sack::SackSlot,
    view::{BAG_COLUMNS, GAP, SLOT_SIZE, View, grid},
};
use crate::{
    items::{
        chest::Chest,
        inventory::{Inventory, Item, Place},
        sack::AtSack,
        vault::AtVault,
    },
    online::LocalPlayer,
    render::atlas::Atlas,
    state::AppState,
    ui::{
        framed, item_card, scroll,
        style::{Surface, paper_text},
        window_place,
    },
};

/// Rows that can be seen at once. The half one says that there are others.
pub(super) const ROWS: f32 = 5.5;
/// Width of the window of the inventory and of the space beside it.
const INVENTORY_WIDTH: f32 = 430.0;

/// The slots, which can be moved with the wheel.
#[derive(Component)]
pub(super) struct SlotList;

/// Card of the item under the mouse.
#[derive(Component)]
pub(super) struct Tip;

pub(super) struct Container {
    pub(super) title: &'static str,
    pub(super) slots: usize,
    pub(super) used: usize,
    pub(super) place: fn(usize) -> Place,
    pub(super) hint: &'static str,
    /// How far the player had scrolled.
    pub(super) at: ScrollPosition,
}

impl View<'_> {
    /// `buttons` are those under the slots.
    pub(super) fn container(
        &self,
        parent: &mut ChildSpawnerCommands,
        container: Container,
        buttons: impl FnOnce(&mut ChildSpawnerCommands),
    ) {
        parent
            .spawn(framed(Node::default(), Surface::Paper))
            .with_children(|panel| {
                let used = format!("{}/{}", container.used, container.slots);
                self.header(panel, container.title, Some(used), false);
                panel
                    .spawn((
                        SlotList,
                        Node {
                            max_height: px(ROWS * (SLOT_SIZE + GAP)),
                            overflow: Overflow::scroll_y(),
                            ..grid(BAG_COLUMNS)
                        },
                        container.at,
                    ))
                    .observe(scroll)
                    .with_children(|slots| {
                        for index in 0..container.slots {
                            self.slot(slots, (container.place)(index));
                        }
                    });
                panel
                    .spawn((
                        Node {
                            justify_content: JustifyContent::Center,
                            column_gap: px(12),
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .with_children(buttons);
                panel.spawn(paper_text(self.atlas, container.hint, 18.0));
            });
    }
}

pub(super) fn describe(
    mut commands: Commands,
    atlas: Res<Atlas>,
    hovered: Res<HoverMap>,
    buttons: Res<ButtonInput<MouseButton>>,
    slots: Query<&ItemSlot>,
    sack_slots: Query<&SackSlot>,
    player: Single<(&Inventory, Has<AtVault>, Option<&AtSack>), With<LocalPlayer>>,
    // Whether the item is in the inventory.
    mut shown: Local<Option<(bool, Item)>>,
    drawn: Query<Entity, With<Tip>>,
) {
    let (inventory, is_at_vault, sack) = *player;
    // Whoever drags an item looks at where to put it.
    let is_reading = (is_at_vault || sack.is_some()) && !buttons.pressed(MouseButton::Left);
    let own = |entity| {
        let place = slots.get(entity).ok()?.0;
        let item = inventory.get(place, &Chest::default())?;
        Some((!place.is_in_vault(), item))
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
    if is_in_inventory && let Val::Px(right) = node.right {
        node.right = px(right + INVENTORY_WIDTH);
    }
    commands
        .spawn((
            Tip,
            node,
            Pickable::IGNORE,
            // Over the windows, under what is dragged.
            GlobalZIndex(5),
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|tip| item_card::draw(tip, &atlas, item, None));
}
