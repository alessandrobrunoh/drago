use serde::{Deserialize, Serialize};

use super::{AttackDef, Stats};
use crate::{ItemId, SpellId};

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

    /// Groups of spells of an item for this place: a weapon has one for each of
    /// its three keys.
    pub const fn groups(self) -> usize {
        match self {
            Self::Weapon => MOST_GROUPS,
            Self::Helmet | Self::Armor | Self::Shoes => 1,
        }
    }
}

/// Groups of spells that an item can have, at most.
pub const MOST_GROUPS: usize = 3;

/// Spells of an item. The player chooses one from each group. The choice is
/// saved with the key of the spell, so their order can change.
pub type SpellGroups = &'static [&'static [SpellId]];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ItemDef {
    pub name: &'static str,
    pub slot: Slot,
    /// From 1 to 3. The three tiers of an item are three items.
    pub tier: Option<u8>,
    /// Item of the first tier from which this one copies what it does not write.
    pub like: Option<ItemId>,
    /// What it adds to whoever wears it.
    pub stats: Stats,
    /// Only for weapons.
    pub attack: Option<AttackDef>,
    pub spells: SpellGroups,
}

impl ItemDef {
    /// Without bonuses. Name, slot and spells are always written.
    pub(crate) const PLAIN: Self = Self {
        name: "",
        slot: Slot::Weapon,
        tier: None,
        like: None,
        stats: Stats::ZERO,
        attack: None,
        spells: &[],
    };

    pub(crate) const fn check(&self) {
        assert!(!self.name.is_empty(), "the name is empty");
        assert!(
            matches!(self.tier, Some(1..=3)),
            "weapons and clothes have a `tier` from 1 to 3"
        );
        assert!(
            self.spells.len() == self.slot.groups(),
            "a weapon needs three groups of spells, helmet, armor and shoes one"
        );
        let mut index = 0;
        while index < self.spells.len() {
            assert!(!self.spells[index].is_empty(), "an empty group of spells");
            index += 1;
        }
        let is_weapon = matches!(self.slot, Slot::Weapon);
        assert!(
            is_weapon == self.attack.is_some(),
            "a weapon needs an `attack`, and nothing else has one"
        );
        if let Some(attack) = &self.attack {
            attack.check();
        }
    }

    /// Every spell it can give.
    pub fn all_spells(&self) -> impl Iterator<Item = SpellId> {
        self.spells.iter().flat_map(|group| group.iter().copied())
    }
}
