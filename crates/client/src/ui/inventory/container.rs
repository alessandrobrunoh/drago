//! Something with many slots beside the inventory. It scrolls, and the item under
//! the mouse is described over the other window: there is no room for the card
//! between the two.

use bevy::{picking::hover::HoverMap, prelude::*};

use super::{
    ItemSlot,
    view::{BAG_COLUMNS, GAP, SLOT_SIZE, View, grid},
};
use crate::{
    items::{
        chest::Chest,
        inventory::{Inventory, Item, Place},
        vault::AtVault,
    },
    online::LocalPlayer,
    render::atlas::Atlas,
    state::AppState,
    ui::{MUTED, item_card, label, panel, scroll, window_place},
};

/// Rows that can be seen at once. The half one says that there are others.
const ROWS: f32 = 5.5;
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
        parent.spawn(panel(Node::default())).with_children(|panel| {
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
            panel.spawn(label(self.atlas, container.hint, 18.0, MUTED));
        });
    }
}

pub(super) fn describe(
    mut commands: Commands,
    atlas: Res<Atlas>,
    hovered: Res<HoverMap>,
    buttons: Res<ButtonInput<MouseButton>>,
    slots: Query<&ItemSlot>,
    player: Single<(&Inventory, Has<AtVault>), With<LocalPlayer>>,
    mut shown: Local<Option<(Place, Item)>>,
    drawn: Query<Entity, With<Tip>>,
) {
    let (inventory, is_at_vault) = *player;
    // Whoever drags an item looks at where to put it.
    let is_reading = is_at_vault && !buttons.pressed(MouseButton::Left);
    let place = hovered
        .values()
        .flat_map(|entities| entities.keys())
        .find_map(|entity| slots.get(*entity).ok())
        .map(|slot| slot.0)
        .filter(|_| is_reading);
    let wanted = place.and_then(|place| Some((place, inventory.get(place, &Chest::default())?)));
    if *shown == wanted {
        return;
    }
    *shown = wanted;
    for entity in &drawn {
        commands.entity(entity).despawn();
    }
    let Some((place, item)) = wanted else {
        return;
    };
    let mut node = window_place();
    if !place.is_in_vault()
        && let Val::Px(right) = node.right
    {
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
