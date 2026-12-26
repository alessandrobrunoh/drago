//! Clicks and drags on the items.

use bevy::{ecs::system::SystemParam, prelude::*, window::PrimaryWindow};

use super::{Ghost, InventoryWindow, ItemSlot, view::icon_node};
use crate::{
    actors::player::PlayerCommand,
    combat::{fight::InCombat, spells::SpellId},
    input::Notice,
    items::{
        chest::{AtChest, Chest},
        inventory::{Inventory, Place},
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

/// Asks to move items. Whoever runs the rules has the last word.
#[derive(SystemParam)]
pub(super) struct Hands<'w, 's> {
    player: Single<'w, 's, (&'static Inventory, Has<AtChest>, Has<InCombat>), With<LocalPlayer>>,
    chest: Res<'w, Chest>,
    window: ResMut<'w, InventoryWindow>,
    orders: MessageWriter<'w, PlayerCommand>,
    notices: MessageWriter<'w, Notice>,
}

impl Hands<'_, '_> {
    /// Returns whether the order was given: in combat some are not possible.
    fn order(&mut self, order: PlayerCommand) -> bool {
        let (_, _, is_fighting) = *self.player;
        if is_fighting && order.changes_equipment() {
            self.notices
                .write(Notice("In combattimento non puoi cambiare spell"));
            return false;
        }
        self.orders.write(order);
        true
    }

    /// Where it is not allowed, the item simply stays in its place.
    fn move_item(&mut self, from: Place, to: Place) {
        let (inventory, is_at_chest, _) = *self.player;
        if inventory.can_swap(from, to, is_at_chest.then_some(&*self.chest))
            && self.order(PlayerCommand::MoveItem { from, to })
        {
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

/// Left click selects an item, right click moves it where it is most useful.
pub(super) fn click_slot(click: On<PointerClick>, slots: Query<&ItemSlot>, mut hands: Hands) {
    let Ok(&ItemSlot(place)) = slots.get(click.event_target()) else {
        return;
    };
    let (inventory, ..) = *hands.player;
    let Some(item) = inventory.get(place, &hands.chest) else {
        return;
    };
    match click.button {
        PointerButton::Primary => hands.window.selected = Some(place),
        PointerButton::Secondary => {
            let target = match place {
                Place::Bag(_) => Some(Place::Equipped(item.def().slot)),
                Place::Equipped(_) | Place::Chest(_) => inventory.first_free(),
            };
            if let Some(target) = target {
                hands.move_item(place, target);
            }
        }
        PointerButton::Middle => {}
    }
}

pub(super) fn start_drag(
    drag: On<PointerDragStart>,
    mut commands: Commands,
    atlas: Res<Atlas>,
    slots: Query<&ItemSlot>,
    inventory: Single<&Inventory, With<LocalPlayer>>,
    chest: Res<Chest>,
) {
    let Ok(slot) = slots.get(drag.event_target()) else {
        return;
    };
    let Some(item) = inventory.get(slot.0, &chest) else {
        return;
    };
    if drag.button == PointerButton::Primary {
        commands.spawn((
            Ghost,
            Node {
                position_type: PositionType::Absolute,
                ..icon_node()
            },
            atlas.picture(Sheet::Effects, item_icon(item.id)),
            GlobalZIndex(10),
            Visibility::Hidden,
            Pickable::IGNORE,
            DespawnOnExit(AppState::Playing),
        ));
    }
}

pub(super) fn drop_on_slot(drop: On<PointerDragDrop>, slots: Query<&ItemSlot>, mut hands: Hands) {
    let (Ok(from), Ok(to)) = (slots.get(drop.dropped), slots.get(drop.event_target())) else {
        return;
    };
    if drop.button == PointerButton::Primary {
        hands.move_item(from.0, to.0);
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
