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

    /// Whether an item for this place can have so many groups of spells: a
    /// weapon has one for each of its three keys, and so do the animals that
    /// fight.
    const fn suits(self, groups: usize) -> bool {
        match self {
            Self::Weapon => groups == MOST_GROUPS,
            Self::Helmet | Self::Armor | Self::Shoes => groups == 1,
            Self::Mount => groups == MOST_GROUPS || groups == 0,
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

/// Groups of spells that an item can have, at most.
pub const MOST_GROUPS: usize = 3;

/// Spells of an item. The player chooses one from each group. The choice is
/// saved with the key of the spell, so their order can change.
pub type SpellGroups = &'static [&'static [SpellId]];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ItemDef {
    pub name: &'static str,
    pub slot: Slot,
    /// From 1 to 3. The three tiers of an item are three items. Animals have
    /// none.
    pub tier: Option<u8>,
    /// Item of the first tier from which this one copies what it does not write.
    pub like: Option<ItemId>,
    /// What it adds to whoever wears it.
    pub stats: Stats,
    /// Only for weapons, and for the animals that fight.
    pub attack: Option<AttackDef>,
    /// Only for the slot of the mounts.
    pub mount: Option<MountDef>,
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
        mount: None,
        spells: &[],
    };

    pub(crate) const fn check(&self) {
        assert!(!self.name.is_empty(), "the name is empty");
        let is_mount = matches!(self.slot, Slot::Mount);
        assert!(
            is_mount == self.mount.is_some(),
            "`mount` goes with `slot = Mount`, and only with it"
        );
        assert!(
            if is_mount {
                self.tier.is_none()
            } else {
                matches!(self.tier, Some(1..=3))
            },
            "weapons and clothes have a `tier` from 1 to 3, animals none"
        );
        assert!(
            self.slot.suits(self.spells.len()),
            "a weapon needs three groups of spells, helmet, armor and shoes one, a mount three or none"
        );
        let mut index = 0;
        while index < self.spells.len() {
            assert!(!self.spells[index].is_empty(), "an empty group of spells");
            index += 1;
        }
        assert!(
            (self.spells.len() == MOST_GROUPS) == self.attack.is_some(),
            "weapons and animals that fight need an `attack`, and nothing else has one"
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
