//! Clicks and drags on the items.

use bevy::{ecs::system::SystemParam, picking::hover::HoverMap, prelude::*, window::PrimaryWindow};

use super::{
    Ghost, InventoryWindow, ItemSlot, Windows, discard::Discarding, sack::SackSlot, view::icon_node,
};
use crate::{
    actors::player::PlayerCommand,
    combat::{fight::InCombat, spells::SpellId},
    input::{FULL_BAG, FULL_VAULT, Notice},
    items::{
        catalog::ItemId,
        chest::{AtChest, Chests},
        inventory::{Inventory, Item, Place},
        sack::{AtSack, Taking},
        vault::AtVault,
    },
    online::LocalPlayer,
    render::atlas::{Atlas, Sheet, item_icon},
    state::AppState,
    ui::{ICON, SLOT},
};

pub(super) fn paint_on_over(over: On<PointerOver>, mut slots: Query<&mut BackgroundColor>) {
    if let Ok(mut color) = slots.get_mut(over.event_target()) {
        color.0 = SLOT.lighter(0.09);
    }
}

pub(super) fn paint_on_out(out: On<PointerOut>, mut slots: Query<&mut BackgroundColor>) {
    if let Ok(mut color) = slots.get_mut(out.event_target()) {
        color.0 = SLOT;
    }
}

type Owner = (
    &'static Inventory,
    Option<&'static AtChest>,
    Has<AtVault>,
    Option<&'static AtSack>,
    Has<InCombat>,
);

/// Asks to move items. Whoever runs the rules has the last word.
#[derive(SystemParam)]
pub(super) struct Hands<'w, 's> {
    player: Single<'w, 's, Owner, With<LocalPlayer>>,
    chests: Chests<'w, 's>,
    window: ResMut<'w, InventoryWindow>,
    discarding: ResMut<'w, Discarding>,
    orders: MessageWriter<'w, PlayerCommand>,
    pub(super) notices: MessageWriter<'w, Notice>,
}

impl Hands<'_, '_> {
    pub(super) fn inventory(&self) -> &Inventory {
        self.player.0
    }

    /// The sack that is open.
    pub(super) fn sack(&self) -> Option<&AtSack> {
        self.player.3
    }

    fn item(&self, place: Place) -> Option<Item> {
        let (inventory, at_chest, ..) = *self.player;
        inventory.get(place, self.chests.open(at_chest))
    }

    /// Whether an order can be given: in combat some are not possible.
    fn can_order(&mut self, order: PlayerCommand) -> bool {
        let (.., is_fighting) = *self.player;
        if is_fighting && order.changes_equipment() {
            self.notices
                .write(Notice("In combattimento non puoi cambiare spell"));
            return false;
        }
        true
    }

    /// Returns whether the order was given.
    pub(super) fn order(&mut self, order: PlayerCommand) -> bool {
        let can_order = self.can_order(order);
        if can_order {
            self.orders.write(order);
        }
        can_order
    }

    fn ask_to_discard(&mut self, place: Place) {
        // What is in the chest belongs to everybody, and what is in the vault is
        // there to be safe.
        if place.is_in_chest() || place.is_in_vault() {
            return;
        }
        // What is bound stays with its owner.
        let Some(item) = self.item(place).filter(|item| !item.def().bound) else {
            return;
        };
        if self.can_order(PlayerCommand::Discard {
            place,
            item: item.id,
        }) {
            self.discarding.0 = Some((place, item.id));
        }
    }

    /// The player said yes.
    pub(super) fn discard(&mut self) {
        if let Some((place, item)) = self.discarding.0.take() {
            self.order(PlayerCommand::Discard { place, item });
        }
    }

    /// Where it is not allowed, the item simply stays in its place.
    fn move_item(&mut self, from: Place, to: Place) {
        let (inventory, at_chest, ..) = *self.player;
        let chest = at_chest.map(|at| self.chests.open(Some(at)));
        if inventory.can_swap(from, to, chest) && self.order(PlayerCommand::MoveItem { from, to }) {
            self.window.selected = Some(to);
        }
    }
}

pub(super) fn choose_spell(place: Place) -> impl Fn(&mut EntityCommands, SpellId) {
    move |button, spell| {
        button.observe(move |click: On<PointerClick>, mut hands: Hands| {
            if click.button == PointerButton::Primary {
                hands.order(PlayerCommand::ChooseSpell { place, spell });
            }
        });
    }
}

pub(super) fn use_item(place: Place, item: ItemId) -> impl Fn(On<PointerClick>, Hands) {
    move |click, mut hands| {
        if click.button == PointerButton::Primary {
            hands.order(PlayerCommand::Consume { place, item });
        }
    }
}

/// Left click selects an item, right click moves it where it is most useful.
pub(super) fn click_slot(click: On<PointerClick>, slots: Query<&ItemSlot>, mut hands: Hands) {
    let Ok(&ItemSlot(place)) = slots.get(click.event_target()) else {
        return;
    };
    let (inventory, _, is_at_vault, ..) = *hands.player;
    let Some(item) = hands.item(place) else {
        return;
    };
    match click.button {
        PointerButton::Primary => hands.window.selected = Some(place),
        PointerButton::Secondary => {
            let (target, refusal) = match place {
                Place::Bag(_) if is_at_vault => (inventory.vault_place_for(item), Some(FULL_VAULT)),
                Place::Bag(_) => (item.def().slot.map(Place::Equipped), None),
                // It only makes room for another one.
                Place::Equipped(_) if item.def().bound => (None, None),
                Place::Equipped(_) | Place::Chest(_) | Place::Vault(_) => {
                    (inventory.place_for(item), Some(FULL_BAG))
                }
            };
            if let Some(target) = target {
                hands.move_item(place, target);
            } else if let Some(refusal) = refusal {
                hands.notices.write(refusal);
            }
        }
        PointerButton::Middle => {}
    }
}

/// What does not fit stays in the bag, and the player is told.
pub(super) fn deposit_materials(click: On<PointerClick>, mut hands: Hands) {
    if click.button != PointerButton::Primary {
        return;
    }
    let (inventory, ..) = *hands.player;
    let mut after = inventory.clone();
    let has_room = after.deposit_materials();
    if after != *inventory {
        hands.order(PlayerCommand::DepositMaterials);
    }
    if !has_room {
        hands.notices.write(FULL_VAULT);
    }
}

pub(super) fn start_drag(
    drag: On<PointerDragStart>,
    mut commands: Commands,
    atlas: Res<Atlas>,
    slots: Query<&ItemSlot>,
    player: Single<(&Inventory, Option<&AtChest>), With<LocalPlayer>>,
    chests: Chests,
) {
    let (inventory, at_chest) = *player;
    let Ok(slot) = slots.get(drag.event_target()) else {
        return;
    };
    let Some(item) = inventory.get(slot.0, chests.open(at_chest)) else {
        return;
    };
    if drag.button == PointerButton::Primary {
        spawn_ghost(&mut commands, &atlas, item.id);
    }
}

/// The icon that follows the mouse until the button is let go.
pub(super) fn spawn_ghost(commands: &mut Commands, atlas: &Atlas, item: ItemId) {
    commands.spawn((
        Ghost,
        Node {
            position_type: PositionType::Absolute,
            ..icon_node()
        },
        atlas.picture(Sheet::Effects, item_icon(item)),
        GlobalZIndex(10),
        Visibility::Hidden,
        Pickable::IGNORE,
        DespawnOnExit(AppState::Playing),
    ));
}

pub(super) fn drop_on_slot(
    drop: On<PointerDragDrop>,
    slots: Query<&ItemSlot>,
    sack_slots: Query<&SackSlot>,
    mut hands: Hands,
) {
    if drop.button != PointerButton::Primary {
        return;
    }
    let Ok(to) = slots.get(drop.event_target()) else {
        return;
    };
    if let Ok(from) = slots.get(drop.dropped) {
        hands.move_item(from.0, to.0);
    } else if let Ok(from) = sack_slots.get(drop.dropped) {
        // Whatever the slot, it goes where the bag has room.
        hands.take(Taking::Item(from.0));
    }
}

/// Inside the windows, but not on a slot, an item simply goes back to its place.
/// Outside, the game asks whether to destroy it.
pub(super) fn drop_outside(
    drag: On<PointerDragEnd>,
    slots: Query<&ItemSlot>,
    hovered: Res<HoverMap>,
    parents: Query<&ChildOf>,
    windows: Query<(), With<Windows>>,
    mut hands: Hands,
) {
    let Ok(&ItemSlot(place)) = slots.get(drag.event_target()) else {
        return;
    };
    let is_inside = hovered
        .values()
        .flat_map(|entities| entities.keys())
        .flat_map(|entity| parents.iter_ancestors(*entity))
        .any(|ancestor| windows.contains(ancestor));
    if drag.button == PointerButton::Primary && !is_inside {
        hands.ask_to_discard(place);
    }
}

pub(super) fn follow_mouse(
    mut commands: Commands,
    mouse: Res<ButtonInput<MouseButton>>,
    window: Single<&Window, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    mut ghosts: Query<(Entity, &mut Node, &mut Visibility), With<Ghost>>,
) {
    for (entity, mut node, mut visibility) in &mut ghosts {
        if !mouse.pressed(MouseButton::Left) {
            commands.entity(entity).despawn();
        } else if let Some(cursor) = window.cursor_position() {
            let corner = cursor / scale.0 - ICON / 2.0;
            node.left = px(corner.x);
            node.top = px(corner.y);
            visibility.set_if_neq(Visibility::Inherited);
        }
    }
}
