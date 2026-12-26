//! Bag, equipment and the rules to move items around, chest included.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::{
    catalog::{ItemDef, ItemId, MOST_GROUPS, Slot},
    chest::Chest,
};
use crate::{
    actors::ActorKind,
    combat::{
        attack::Arms,
        damage::Health,
        definition::AttackDef,
        mana::Mana,
        spells::SpellId,
        stats::{Sheet, Stats},
    },
    config::{BAG_SLOTS, CHEST_SLOTS},
};

/// An item owned by someone, with the spells chosen by its owners: they go with
/// it when it changes hands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    pub id: ItemId,
    /// Place of the chosen spell in each group.
    chosen: [u8; MOST_GROUPS],
    /// Number that no other item has, given by the server when the item is
    /// saved for the first time. It follows the item from owner to owner.
    #[serde(skip)]
    pub serial: Option<u128>,
}

impl Item {
    pub fn new(id: ItemId) -> Self {
        Self {
            id,
            chosen: [0; MOST_GROUPS],
            serial: None,
        }
    }

    pub fn def(&self) -> &'static ItemDef {
        self.id.def()
    }

    /// Chooses a spell in place of the other of its group. Returns false when
    /// the item does not have it.
    pub fn choose(&mut self, spell: SpellId) -> bool {
        for (group, chosen) in self.def().spells.iter().zip(&mut self.chosen) {
            if let Some(place) = group.iter().position(|other| *other == spell) {
                *chosen = place as u8;
                return true;
            }
        }
        false
    }

    /// The chosen spell of a group.
    pub fn spell(&self, group: usize) -> Option<SpellId> {
        let spells = self.def().spells.get(group)?;
        let chosen = usize::from(*self.chosen.get(group)?);
        spells.get(chosen).or(spells.first()).copied()
    }

    /// The chosen spells, one for each group.
    pub fn spells(&self) -> impl Iterator<Item = SpellId> {
        (0..self.def().spells.len()).filter_map(|group| self.spell(group))
    }
}

/// A place that can hold an item.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Place {
    Bag(usize),
    Equipped(Slot),
    Chest(usize),
}

impl Place {
    pub fn is_in_chest(self) -> bool {
        matches!(self, Self::Chest(_))
    }
}

/// Keys that cast spells, in the order shown on the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpellKey {
    Q,
    W,
    E,
    R,
    D,
    F,
}

impl SpellKey {
    pub const ALL: [Self; 6] = [Self::Q, Self::W, Self::E, Self::R, Self::D, Self::F];

    pub fn label(self) -> &'static str {
        match self {
            Self::Q => "Q",
            Self::W => "W",
            Self::E => "E",
            Self::R => "R",
            Self::D => "D",
            Self::F => "F",
        }
    }

    /// Item that gives the spell of this key, and group of its spells.
    pub fn source(self) -> (Slot, usize) {
        match self {
            Self::Q => (Slot::Weapon, 0),
            Self::W => (Slot::Weapon, 1),
            Self::E => (Slot::Weapon, 2),
            Self::R => (Slot::Helmet, 0),
            Self::D => (Slot::Armor, 0),
            Self::F => (Slot::Shoes, 0),
        }
    }
}

/// What a player owns.
#[derive(Component, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Inventory {
    bag: [Option<Item>; BAG_SLOTS],
    equipped: [Option<Item>; 4],
}

impl Default for Inventory {
    /// Leather set, sword in hand, the other weapons in the bag.
    fn default() -> Self {
        let mut bag = [None; BAG_SLOTS];
        bag[0] = Some(Item::new(ItemId::Bow));
        bag[1] = Some(Item::new(ItemId::HolyStaff));
        let equipped = [
            ItemId::Sword,
            ItemId::LeatherHelmet,
            ItemId::LeatherJacket,
            ItemId::LeatherBoots,
        ]
        .map(|id| Some(Item::new(id)));
        Self { bag, equipped }
    }
}

impl Inventory {
    /// Puts an item in the first free slot. Returns false when the bag is full.
    pub fn add(&mut self, item: Item) -> bool {
        match self.bag.iter_mut().find(|slot| slot.is_none()) {
            Some(slot) => {
                *slot = Some(item);
                true
            }
            None => false,
        }
    }

    pub fn first_free(&self) -> Option<Place> {
        self.bag.iter().position(Option::is_none).map(Place::Bag)
    }

    pub fn equipped(&self, slot: Slot) -> Option<Item> {
        self.equipped[slot as usize]
    }

    pub fn weapon(&self) -> Option<ItemId> {
        self.equipped(Slot::Weapon).map(|item| item.id)
    }

    pub fn spell(&self, key: SpellKey) -> Option<SpellId> {
        let (slot, group) = key.source();
        self.equipped(slot)?.spell(group)
    }

    /// Auto attack of the weapon in hand.
    pub fn attack(&self) -> Option<AttackDef> {
        self.weapon()?.def().attack
    }

    /// Whether the equipment gives a spell right now.
    pub fn knows(&self, spell: SpellId) -> bool {
        SpellKey::ALL
            .iter()
            .any(|key| self.spell(*key) == Some(spell))
    }

    pub fn get(&self, place: Place, chest: &Chest) -> Option<Item> {
        match place {
            Place::Bag(index) => self.bag.get(index).copied().flatten(),
            Place::Equipped(slot) => self.equipped(slot),
            Place::Chest(index) => chest.items.get(index).copied().flatten(),
        }
    }

    /// Chooses one of the spells of an item. Nothing changes if it is not there.
    pub fn choose_spell(&mut self, place: Place, spell: SpellId) {
        let slot = match place {
            Place::Bag(index) => self.bag.get_mut(index),
            Place::Equipped(slot) => self.equipped.get_mut(slot as usize),
            Place::Chest(_) => None,
        };
        if let Some(Some(item)) = slot {
            item.choose(spell);
        }
    }

    pub fn empty() -> Self {
        Self {
            bag: [None; BAG_SLOTS],
            equipped: [None; 4],
        }
    }

    /// Everything the player owns, each thing with its place.
    pub fn items(&self) -> impl Iterator<Item = (Place, Item)> {
        let bag = (0..).map(Place::Bag).zip(self.bag);
        let worn = Slot::ALL
            .map(Place::Equipped)
            .into_iter()
            .zip(self.equipped);
        bag.chain(worn)
            .filter_map(|(place, item)| Some((place, item?)))
    }

    pub fn items_mut(&mut self) -> impl Iterator<Item = &mut Item> {
        self.bag.iter_mut().chain(&mut self.equipped).flatten()
    }

    /// Puts an item in a free place where it fits. Returns false otherwise.
    pub fn put(&mut self, place: Place, item: Item) -> bool {
        let is_free = self.get(place, &Chest::default()).is_none();
        if !is_free || place.is_in_chest() || !fits(Some(item), place) {
            return false;
        }
        match place {
            Place::Bag(index) => self.bag[index] = Some(item),
            Place::Equipped(slot) => self.equipped[slot as usize] = Some(item),
            Place::Chest(_) => unreachable!("refused above"),
        }
        true
    }

    /// Whether an item can move, swapping place with the one already there.
    /// `chest` is missing when the player is not looking into it.
    pub fn can_swap(&self, from: Place, to: Place, chest: Option<&Chest>) -> bool {
        self.find_swap(from, to, chest).is_some()
    }

    /// Moves an item, swapping it with the one already there. Nothing changes
    /// and false is returned when [`Self::can_swap`] says no.
    pub fn swap(&mut self, from: Place, to: Place, mut chest: Option<&mut Chest>) -> bool {
        let Some((item, other)) = self.find_swap(from, to, chest.as_deref()) else {
            return false;
        };
        for (place, item) in [(from, other), (to, Some(item))] {
            match (place, chest.as_deref_mut()) {
                (Place::Bag(index), _) => self.bag[index] = item,
                (Place::Equipped(slot), _) => self.equipped[slot as usize] = item,
                (Place::Chest(index), Some(chest)) => chest.items[index] = item,
                (Place::Chest(_), None) => unreachable!("checked by find_swap"),
            }
        }
        true
    }

    /// The item to move and the one it takes the place of.
    fn find_swap(
        &self,
        from: Place,
        to: Place,
        chest: Option<&Chest>,
    ) -> Option<(Item, Option<Item>)> {
        if from == to || (chest.is_none() && (from.is_in_chest() || to.is_in_chest())) {
            return None;
        }
        let get = |place| match (place, chest) {
            (Place::Chest(index), Some(chest)) => chest.items.get(index).copied().flatten(),
            _ => self.get(place, &Chest::default()),
        };
        let item = get(from)?;
        let other = get(to);
        (fits(Some(item), to) && fits(other, from)).then_some((item, other))
    }

    /// Values of a player who wears this, without effects.
    pub fn stats(&self) -> Stats {
        let base = ActorKind::Player.def().stats;
        let worn = self.equipped.iter().flatten();
        worn.fold(base, |stats, item| stats.wearing(&item.def().stats))
    }
}

fn fits(item: Option<Item>, place: Place) -> bool {
    let is_real = match place {
        Place::Bag(index) => index < BAG_SLOTS,
        Place::Chest(index) => index < CHEST_SLOTS,
        Place::Equipped(_) => true,
    };
    let suits = match (item, place) {
        (Some(item), Place::Equipped(slot)) => item.def().slot == slot,
        _ => true,
    };
    is_real && suits
}

/// Weapon in the hands of a player: the only part of the equipment that
/// everybody sees.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Held(pub Option<ItemId>);

type Dressed = (
    &'static Inventory,
    &'static mut Sheet,
    &'static mut Health,
    &'static mut Mana,
    &'static mut Arms,
    &'static mut Held,
);

/// Values and weapon in hand follow the equipment.
pub(super) fn apply_equipment(mut players: Query<Dressed, Changed<Inventory>>) {
    for (inventory, mut sheet, mut health, mut mana, mut arms, mut held) in &mut players {
        let stats = inventory.stats();
        sheet.set_if_neq(Sheet(stats));
        if health.max != stats.health {
            health.set_max(stats.health);
        }
        if mana.max != stats.mana {
            mana.set_max(stats.mana);
        }
        arms.set_if_neq(Arms(inventory.attack()));
        held.set_if_neq(Held(inventory.weapon()));
    }
}
