use serde::{Deserialize, Serialize};

use crate::SpellId;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum Slot {
    Weapon,
    Helmet,
    Armor,
    Shoes,
    /// The animal to ride: see [`MountDef`].
    Mount,
}

impl Slot {
    pub const ALL: [Self; 5] = [
        Self::Weapon,
        Self::Helmet,
        Self::Armor,
        Self::Shoes,
        Self::Mount,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Weapon => "Arma",
            Self::Helmet => "Elmo",
            Self::Armor => "Armatura",
            Self::Shoes => "Scarpe",
            Self::Mount => "Cavalcatura",
        }
    }

    /// Name used in saved games. It must never change.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Weapon => "weapon",
            Self::Helmet => "helmet",
            Self::Armor => "armor",
            Self::Shoes => "shoes",
            Self::Mount => "mount",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|slot| slot.key() == key)
    }
}

/// Spells an item gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemSpells {
    /// An animal that only runs.
    None,
    /// Primary, secondary and ultimate of a weapon, or of an animal.
    All([SpellId; 3]),
    /// One of two, chosen by the player. The choice is saved as a place in this
    /// list, so their order must never change.
    One([SpellId; 2]),
}

impl ItemSpells {
    pub(crate) const fn new(slot: Slot, spells: &[SpellId]) -> Self {
        match (slot, spells) {
            (Slot::Weapon | Slot::Mount, &[primary, secondary, ultimate]) => {
                Self::All([primary, secondary, ultimate])
            }
            (Slot::Mount, &[]) => Self::None,
            (Slot::Weapon, _) => panic!("a weapon needs three spells"),
            (Slot::Mount, _) => panic!("a mount needs three spells or none"),
            (_, &[first, second]) => Self::One([first, second]),
            _ => panic!("helmet, armor and shoes need two spells to choose from"),
        }
    }
}

/// How an animal is, when somebody rides it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MountDef {
    /// Share of the walking speed added: `0.7` means +70%.
    pub speed: f32,
    /// Its own health: it takes the blows in place of the rider.
    pub health: f32,
    /// Seconds to call it from far away.
    pub call: f32,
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
    /// Only for the slot of the mounts.
    pub mount: Option<MountDef>,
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
        mount: None,
        spells: ItemSpells::None,
    };

    pub(crate) const fn check(&self) {
        assert!(!self.name.is_empty(), "the name is empty");
        assert!(
            matches!(self.slot, Slot::Mount) == self.mount.is_some(),
            "`mount` goes with `slot = Mount`, and only with it"
        );
    }
}
