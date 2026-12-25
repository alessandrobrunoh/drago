use serde::{Deserialize, Serialize};

use crate::SpellId;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum Slot {
    Weapon,
    Helmet,
    Armor,
    Shoes,
}

impl Slot {
    pub const ALL: [Self; 4] = [Self::Weapon, Self::Helmet, Self::Armor, Self::Shoes];

    pub fn name(self) -> &'static str {
        match self {
            Self::Weapon => "Arma",
            Self::Helmet => "Elmo",
            Self::Armor => "Armatura",
            Self::Shoes => "Scarpe",
        }
    }

    /// Name used in saved games. It must never change.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Weapon => "weapon",
            Self::Helmet => "helmet",
            Self::Armor => "armor",
            Self::Shoes => "shoes",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|slot| slot.key() == key)
    }
}

/// Spells an item gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemSpells {
    /// Primary, secondary and ultimate of a weapon.
    All([SpellId; 3]),
    /// One of two, chosen by the player. The choice is saved as a place in this
    /// list, so their order must never change.
    One([SpellId; 2]),
}

impl ItemSpells {
    pub(crate) const fn new(slot: Slot, spells: &[SpellId]) -> Self {
        match (slot, spells) {
            (Slot::Weapon, &[primary, secondary, ultimate]) => {
                Self::All([primary, secondary, ultimate])
            }
            (Slot::Weapon, _) => panic!("a weapon needs three spells"),
            (_, &[first, second]) => Self::One([first, second]),
            _ => panic!("helmet, armor and shoes need two spells to choose from"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ItemDef {
    pub name: &'static str,
    pub slot: Slot,
    pub health: f32,
    /// Added to the player's power: `0.1` means +10%.
    pub power: f32,
    /// Share of the walking speed added: `0.1` means +10%.
    pub speed: f32,
    pub spells: ItemSpells,
}

impl ItemDef {
    /// Without bonuses. Name, slot and spells are always written.
    pub(crate) const PLAIN: Self = Self {
        name: "",
        slot: Slot::Weapon,
        health: 0.0,
        power: 0.0,
        speed: 0.0,
        spells: ItemSpells::One([SpellId::ALL[0]; 2]),
    };

    pub(crate) const fn check(&self) {
        assert!(!self.name.is_empty(), "the name is empty");
    }
}
