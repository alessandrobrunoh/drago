//! Bag, equipment and the rules to move items around, chest included.

use bevy::prelude::*;

use super::{
    catalog::{ItemDef, ItemId, ItemSpells, Slot},
    chest::Chest,
};
use crate::{
    actors::{ActorKind, Player, Speed},
    combat::{
        damage::{Health, Power},
        spells::SpellId,
    },
    config::BAG_SLOTS,
};

/// An item owned by someone, with the spell chosen by the player.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Item {
    pub id: ItemId,
    choice: usize,
}

impl Item {
    pub fn new(id: ItemId) -> Self {
        Self { id, choice: 0 }
    }

    pub fn def(&self) -> ItemDef {
        self.id.def()
    }

    /// Index of the chosen spell, for items that offer two.
    pub fn choice(&self) -> usize {
        self.choice
    }
}

/// A place that can hold an item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Bag(usize),
    Equipped(Slot),
    Chest(usize),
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
}

#[derive(Resource, Clone, Debug)]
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
        let (slot, index) = match key {
            SpellKey::Q => (Slot::Weapon, 0),
            SpellKey::W => (Slot::Weapon, 1),
            SpellKey::E => (Slot::Weapon, 2),
            SpellKey::R => (Slot::Helmet, 0),
            SpellKey::D => (Slot::Armor, 0),
            SpellKey::F => (Slot::Shoes, 0),
        };
        let item = self.equipped(slot)?;
        Some(match item.def().spells {
            ItemSpells::All(spells) => spells[index],
            ItemSpells::One(spells) => spells[item.choice],
        })
    }

    pub fn get(&self, place: Place, chest: &Chest) -> Option<Item> {
        match place {
            Place::Bag(index) => self.bag.get(index).copied().flatten(),
            Place::Equipped(slot) => self.equipped(slot),
            Place::Chest(index) => chest.items.get(index).copied().flatten(),
        }
    }

    /// Chooses one of the two spells of an item.
    pub fn choose_spell(&mut self, place: Place, choice: usize) {
        let slot = match place {
            Place::Bag(index) => self.bag.get_mut(index),
            Place::Equipped(slot) => self.equipped.get_mut(slot as usize),
            Place::Chest(_) => None,
        };
        if let Some(Some(item)) = slot
            && let ItemSpells::One(spells) = item.def().spells
            && choice < spells.len()
        {
            item.choice = choice;
        }
    }

    /// Moves an item, swapping it with the one already there. Nothing changes
    /// and false is returned when either item does not fit its new place.
    pub fn swap(&mut self, from: Place, to: Place, chest: &mut Chest) -> bool {
        let Some(item) = self.get(from, chest) else {
            return false;
        };
        let other = self.get(to, chest);
        let uses_chest = [from, to]
            .iter()
            .any(|place| matches!(place, Place::Chest(_)));
        let is_allowed = from != to
            && fits(Some(item), to)
            && fits(other, from)
            && (!uses_chest || chest.is_window_open);
        if is_allowed {
            self.set(from, other, chest);
            self.set(to, Some(item), chest);
        }
        is_allowed
    }

    fn set(&mut self, place: Place, item: Option<Item>, chest: &mut Chest) {
        match place {
            Place::Bag(index) => self.bag[index] = item,
            Place::Equipped(slot) => self.equipped[slot as usize] = item,
            Place::Chest(index) => chest.items[index] = item,
        }
    }

    fn worn(&self) -> impl Iterator<Item = ItemDef> {
        self.equipped.iter().flatten().map(Item::def)
    }
}

fn fits(item: Option<Item>, place: Place) -> bool {
    let is_real = match place {
        Place::Bag(index) => index < BAG_SLOTS,
        Place::Chest(index) => index < crate::config::CHEST_SLOTS,
        Place::Equipped(_) => true,
    };
    let suits = match (item, place) {
        (Some(item), Place::Equipped(slot)) => item.def().slot == slot,
        _ => true,
    };
    is_real && suits
}

/// Health, power and speed follow the equipment.
pub(super) fn apply_equipment(
    inventory: Res<Inventory>,
    mut player: Query<(&mut Health, &mut Power, &mut Speed, Ref<Player>)>,
) {
    let Ok((mut health, mut power, mut speed, marker)) = player.single_mut() else {
        return;
    };
    if !inventory.is_changed() && !marker.is_added() {
        return;
    }
    let base = ActorKind::Player.def();
    let sum = |field: fn(&ItemDef) -> f32| inventory.worn().map(|def| field(&def)).sum::<f32>();
    health.set_max(base.health + sum(|def| def.health));
    if marker.is_added() {
        health.current = health.max;
    }
    power.0 = base.power + sum(|def| def.power);
    speed.0 = base.speed * (1.0 + sum(|def| def.speed));
}
