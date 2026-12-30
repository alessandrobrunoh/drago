//! Clicks and drags on the items.

use bevy::{ecs::system::SystemParam, picking::hover::HoverMap, prelude::*, window::PrimaryWindow};

use super::{
    Ghost, InventoryWindow, ItemSlot, Windows,
    discard::Discarding,
    sack::SackSlot,
    split::{Split, Splitting},
    vault::{VaultWindow, find},
    view::{SLOT_ICON, icon_node},
};
use crate::{
    actors::player::PlayerCommand,
    combat::{fight::InCombat, spells::SpellId},
    config::TAB_WEIGHT,
    input::{FULL_BAG, FULL_VAULT, Notice},
    items::{
        catalog::ItemId,
        chest::{AtChest, Chests},
        inventory::{
            Beside, Inventory, Item, MoveRefusal, Place, TOO_HEAVY, is_too_heavy_for,
        },
        sack::{AtSack, Taking},
        tabs::{OpenTab, TabList, WhichTab},
        vault::AtVault,
    },
    online::LocalPlayer,
    render::atlas::{Atlas, Sheet, item_icon},
    state::AppState,
    ui::SLOT,
};

const NO_TAKE: &str = "Da questa scheda non puoi prendere";
const NO_PUT: &str = "In questa scheda non puoi mettere";

/// Color of a square while the mouse is elsewhere, when it is not [`SLOT`].
#[derive(Component)]
pub(super) struct Rest(pub(super) Color);

type Squares<'w, 's> = Query<'w, 's, (&'static mut BackgroundColor, Option<&'static Rest>)>;

pub(super) fn paint_on_over(over: On<PointerOver>, mut slots: Squares) {
    if let Ok((mut color, rest)) = slots.get_mut(over.event_target()) {
        color.0 = rest.map_or(SLOT, |rest| rest.0).lighter(0.09);
    }
}

pub(super) fn paint_on_out(out: On<PointerOut>, mut slots: Squares) {
    if let Ok((mut color, rest)) = slots.get_mut(out.event_target()) {
        color.0 = rest.map_or(SLOT, |rest| rest.0);
    }
}

type Owner = (
    &'static Inventory,
    Option<&'static AtChest>,
    Has<AtVault>,
    Option<&'static AtSack>,
    Has<InCombat>,
    Option<&'static OpenTab>,
    Option<&'static TabList>,
);

/// Asks to move items. Whoever runs the rules has the last word.
#[derive(SystemParam)]
pub(super) struct Hands<'w, 's> {
    player: Single<'w, 's, Owner, With<LocalPlayer>>,
    chests: Chests<'w, 's>,
    window: ResMut<'w, InventoryWindow>,
    discarding: ResMut<'w, Discarding>,
    pub(super) splitting: ResMut<'w, Splitting>,
    /// A system that takes `Hands` cannot ask for this window on its own too.
    pub(super) vault: ResMut<'w, VaultWindow>,
    orders: MessageWriter<'w, PlayerCommand>,
    pub(super) notices: MessageWriter<'w, Notice>,
}

impl Hands<'_, '_> {
    pub(super) fn inventory(&self) -> &Inventory {
        self.player.0
    }

    pub(super) fn is_at_vault(&self) -> bool {
        self.player.2
    }

    /// The sack that is open.
    pub(super) fn sack(&self) -> Option<&AtSack> {
        self.player.3
    }

    fn item(&self, place: Place) -> Option<Item> {
        self.player.0.get_beside(place, self.beside(place, place))
    }

    fn open(&self) -> Option<&OpenTab> {
        self.player.5
    }

    /// What is open next to the inventory, for a move between these places.
    fn beside(&self, from: Place, to: Place) -> Beside<'_> {
        let at_chest = self.player.1;
        match self.open() {
            Some(open) if from.is_in_tab() || to.is_in_tab() => open.into(),
            _ => at_chest.map(|at| self.chests.open(Some(at))).into(),
        }
    }

    /// Moves an item to a tab of the vault, which may not be on the screen.
    pub(super) fn move_to_tab(&mut self, from: Place, to: WhichTab) {
        let Some(item) = self.item(from) else {
            return;
        };
        let open = self.open();
        let is_there = match from {
            Place::Vault(_) => to == WhichTab::Main,
            Place::Tab(_) => open.is_some_and(|open| open.id == to),
            _ => false,
        };
        if is_there {
            return;
        }
        if from.is_in_tab() && !open.is_some_and(|open| open.can_take) {
            self.notices.write(Notice(NO_TAKE));
            return;
        }
        // What the list says, to tell at once why nothing moves.
        let told = self.player.6.and_then(|list| find(list, to));
        let (can_put, weight) = told.map_or((true, 0.0), |info| (info.can_put, info.weight));
        if !can_put {
            self.notices.write(Notice(NO_PUT));
            return;
        }
        let is_full = weight + item.def().weight > TAB_WEIGHT + 0.001;
        if is_full || weight + item.weight() > TAB_WEIGHT + 0.001 {
            self.notices.write(Notice(TOO_HEAVY));
        }
        if !is_full {
            self.order(PlayerCommand::MoveToTab { from, to });
        }
    }

    /// Whether an order can be given: in combat some are not possible.
    fn can_order(&mut self, order: PlayerCommand) -> bool {
        let (_, _, _, _, is_fighting, ..) = *self.player;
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
        if place.is_in_chest() || place.needs_vault() {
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

    /// Where it is not allowed, the item simply stays in its place. What moved
    /// is described next.
    fn move_item(&mut self, from: Place, to: Place) {
        if self.send_move(from, to) {
            self.window.selected = Some(to);
        }
    }

    /// Like [`Self::move_item`], without choosing the item. Returns whether the
    /// order was given.
    fn send_move(&mut self, from: Place, to: Place) -> bool {
        let plan = self.player.0.plan_swap(from, to, self.beside(from, to));
        match plan {
            Ok(plan) => {
                if plan.is_cut {
                    self.notices.write(Notice(TOO_HEAVY));
                }
                return self.order(PlayerCommand::MoveItem { from, to });
            }
            Err(MoveRefusal::NotAllowed) => {
                let may_put = self.open().is_some_and(|open| open.can_put);
                let is_putting = to.is_in_tab() && !may_put;
                self.notices
                    .write(Notice(if is_putting { NO_PUT } else { NO_TAKE }));
            }
            Err(MoveRefusal::TooHeavy) => {
                self.notices.write(Notice(TOO_HEAVY));
            }
            Err(MoveRefusal::TooMany) => {
                self.notices
                    .write(Notice("Lì ne stanno al massimo 10: non si può scambiare"));
            }
            Err(MoveRefusal::Impossible) => {}
        }
        false
    }

    /// From the bag to the tab of the vault on the screen.
    fn deposit_item(&mut self, place: Place, item: Item) {
        let shown = self.vault.shown(self.open());
        if shown != WhichTab::Main {
            self.move_to_tab(place, shown);
            return;
        }
        let is_heavy = is_too_heavy_for(self.inventory().vault(), item);
        match self.inventory().vault_place_for(item) {
            Some(target) if !is_heavy => {
                self.send_move(place, target);
            }
            _ => {
                let full = if is_heavy {
                    Notice(TOO_HEAVY)
                } else {
                    FULL_VAULT
                };
                self.notices.write(full);
            }
        }
    }

    /// Where an item of the vault or of the chest goes in the bag.
    fn place_in_bag(&mut self, place: Place, item: Item) -> Option<Place> {
        if place.is_in_tab() && !self.open().is_some_and(|open| open.can_take) {
            self.notices.write(Notice(NO_TAKE));
            return None;
        }
        let target = self.inventory().place_for(item);
        if target.is_none() {
            self.notices.write(FULL_BAG);
        }
        target
    }

    /// To the other window that is open, if there is one.
    fn send_across(&mut self, place: Place, item: Item) {
        match place {
            Place::Bag(_) => {
                let (_, _, is_at_vault, ..) = *self.player;
                if is_at_vault {
                    self.deposit_item(place, item);
                }
            }
            Place::Chest(_) | Place::Vault(_) | Place::Tab(_) => {
                if let Some(target) = self.place_in_bag(place, item) {
                    self.send_move(place, target);
                }
            }
            Place::Equipped(_) => {}
        }
    }

    /// Asks how many pieces of a pile to take, if it can be split.
    fn ask_to_split(&mut self, place: Place, item: Item) -> bool {
        let may_take = !place.is_in_tab() || self.open().is_some_and(|open| open.can_take);
        let is_kept = matches!(place, Place::Bag(_) | Place::Vault(_) | Place::Tab(_));
        if !is_kept || !item.def().stacks() || item.count < 2 {
            return false;
        }
        if may_take {
            self.splitting.0 = Some(Split::new(place, item));
        } else {
            self.notices.write(Notice(NO_TAKE));
        }
        true
    }

    /// Splits the pile of the dialog, or moves those pieces to the other window.
    /// Whoever runs the rules says why not.
    pub(super) fn split(&mut self, across: bool) {
        let Some(split) = self.splitting.0.take() else {
            return;
        };
        self.window.selected = None;
        self.order(PlayerCommand::SplitStack {
            place: split.place,
            item: split.item,
            amount: split.amount,
            across,
        });
    }
}

/// Whether a key that changes what a click does is held: then nothing is dragged.
pub(super) fn is_modified(keys: &ButtonInput<KeyCode>) -> bool {
    keys.any_pressed([
        KeyCode::ShiftLeft,
        KeyCode::ShiftRight,
        KeyCode::ControlLeft,
        KeyCode::ControlRight,
    ])
}

/// The bag in order. On a copy first: there may be nothing to do.
pub(super) fn tidy(click: On<PointerClick>, mut hands: Hands) {
    if click.button != PointerButton::Primary {
        return;
    }
    let mut after = hands.inventory().clone();
    after.tidy();
    if after != *hands.inventory() {
        hands.window.selected = None;
        hands.order(PlayerCommand::TidyBag);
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

/// Left click selects an item, right click wears it or takes it back. With Shift
/// it goes to the other window, and with Ctrl a pile is split.
pub(super) fn click_slot(
    click: On<PointerClick>,
    slots: Query<&ItemSlot>,
    keys: Res<ButtonInput<KeyCode>>,
    mut hands: Hands,
) {
    let Ok(&ItemSlot(place)) = slots.get(click.event_target()) else {
        return;
    };
    let Some(item) = hands.item(place) else {
        return;
    };
    match click.button {
        PointerButton::Primary => {
            if keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]) {
                hands.send_across(place, item);
            } else if !(keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight])
                && hands.ask_to_split(place, item))
            {
                hands.window.selected = Some(place);
            }
        }
        PointerButton::Secondary => {
            let target = match place {
                Place::Bag(_) => item.def().slot.map(Place::Equipped),
                // It only makes room for another one.
                Place::Equipped(_) if item.def().bound => None,
                Place::Equipped(_) | Place::Chest(_) | Place::Vault(_) | Place::Tab(_) => {
                    hands.place_in_bag(place, item)
                }
            };
            if let Some(target) = target {
                hands.move_item(place, target);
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
    let shown = hands.vault.shown(hands.open());
    let inventory = hands.inventory();
    // The same rules on a copy say what will happen.
    let mut after = inventory.clone();
    let (has_room, is_heavy, is_changed) = match (shown, hands.open()) {
        (WhichTab::Main, _) => {
            let has_room = after.deposit_materials();
            let is_heavy = after.has_materials_too_heavy_for(after.vault());
            (has_room, is_heavy, after != *inventory)
        }
        (_, Some(open)) if open.id == shown && open.can_put => {
            let mut slots = open.items.clone();
            let has_room = after.deposit_materials_into(&mut slots);
            let is_heavy = after.has_materials_too_heavy_for(&slots);
            (has_room, is_heavy, after != *inventory)
        }
        _ => return,
    };
    if is_changed {
        hands.order(PlayerCommand::DepositMaterials);
    }
    if !has_room {
        hands.notices.write(if is_heavy {
            Notice(TOO_HEAVY)
        } else {
            FULL_VAULT
        });
    }
}

pub(super) fn start_drag(
    drag: On<PointerDragStart>,
    mut commands: Commands,
    atlas: Res<Atlas>,
    slots: Query<&ItemSlot>,
    player: Single<(&Inventory, Option<&AtChest>, Option<&OpenTab>), With<LocalPlayer>>,
    chests: Chests,
    mut notices: MessageWriter<Notice>,
    keys: Res<ButtonInput<KeyCode>>,
) {
    let (inventory, at_chest, open) = *player;
    let Ok(slot) = slots.get(drag.event_target()) else {
        return;
    };
    let item = match (slot.0, open) {
        (Place::Tab(_), Some(open)) => inventory.get_beside(slot.0, open),
        _ => inventory.get(slot.0, chests.open(at_chest)),
    };
    let Some(item) = item else {
        return;
    };
    if drag.button != PointerButton::Primary || is_modified(&keys) {
        return;
    }
    if slot.0.is_in_tab() && !open.is_some_and(|open| open.can_take) {
        notices.write(Notice(NO_TAKE));
        return;
    }
    spawn_ghost(&mut commands, &atlas, item.id);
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
    keys: Res<ButtonInput<KeyCode>>,
    mut hands: Hands,
) {
    if drop.button != PointerButton::Primary || is_modified(&keys) {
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
    keys: Res<ButtonInput<KeyCode>>,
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
    if drag.button == PointerButton::Primary && !is_inside && !is_modified(&keys) {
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
            let corner = cursor / scale.0 - SLOT_ICON / 2.0;
            node.left = px(corner.x);
            node.top = px(corner.y);
            visibility.set_if_neq(Visibility::Inherited);
        }
    }
}
