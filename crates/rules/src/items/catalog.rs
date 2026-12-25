//! Every item of the game. This is the only file to edit to tune them.

use serde::{Deserialize, Serialize};

use crate::combat::spells::SpellId;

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
    /// One of two, chosen by the player.
    One([SpellId; 2]),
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum ItemId {
    Sword,
    Bow,
    HolyStaff,
    DragonSpear,
    LeatherHelmet,
    PlateHelmet,
    LeatherJacket,
    PlateArmor,
    LeatherBoots,
    PlateBoots,
}

const HELMET: ItemSpells = ItemSpells::One([SpellId::Purify, SpellId::WarCry]);
const ARMOR: ItemSpells = ItemSpells::One([SpellId::StoneSkin, SpellId::Regeneration]);
const SHOES: ItemSpells = ItemSpells::One([SpellId::Sprint, SpellId::FrostField]);

const fn weapon(name: &'static str, power: f32, spells: [SpellId; 3]) -> ItemDef {
    ItemDef {
        name,
        slot: Slot::Weapon,
        health: 0.0,
        power,
        speed: 0.0,
        spells: ItemSpells::All(spells),
    }
}

impl ItemId {
    pub const ALL: [Self; 10] = [
        Self::Sword,
        Self::Bow,
        Self::HolyStaff,
        Self::DragonSpear,
        Self::LeatherHelmet,
        Self::PlateHelmet,
        Self::LeatherJacket,
        Self::PlateArmor,
        Self::LeatherBoots,
        Self::PlateBoots,
    ];

    /// Name used in saved games. It must never change, even if the item does.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Sword => "sword",
            Self::Bow => "bow",
            Self::HolyStaff => "holy_staff",
            Self::DragonSpear => "dragon_spear",
            Self::LeatherHelmet => "leather_helmet",
            Self::PlateHelmet => "plate_helmet",
            Self::LeatherJacket => "leather_jacket",
            Self::PlateArmor => "plate_armor",
            Self::LeatherBoots => "leather_boots",
            Self::PlateBoots => "plate_boots",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|id| id.key() == key)
    }

    /// Pieces dropped by small enemies.
    pub const PLATE: [Self; 3] = [Self::PlateHelmet, Self::PlateArmor, Self::PlateBoots];

    /// Pieces that can appear in the chest next to the spear.
    pub const PIECES: [Self; 6] = [
        Self::LeatherHelmet,
        Self::PlateHelmet,
        Self::LeatherJacket,
        Self::PlateArmor,
        Self::LeatherBoots,
        Self::PlateBoots,
    ];

    pub const fn def(self) -> ItemDef {
        match self {
            Self::Sword => weapon(
                "Spada",
                0.0,
                [SpellId::Slash, SpellId::StunningBlow, SpellId::Whirlwind],
            ),
            Self::Bow => weapon(
                "Arco",
                0.0,
                [SpellId::Arrow, SpellId::ArrowRain, SpellId::PiercingArrow],
            ),
            Self::HolyStaff => weapon(
                "Bastone sacro",
                0.0,
                [SpellId::Light, SpellId::Heal, SpellId::HolyCircle],
            ),
            Self::DragonSpear => weapon(
                "Lancia del drago",
                0.25,
                [SpellId::Claw, SpellId::Scales, SpellId::FireBreath],
            ),
            Self::LeatherHelmet => ItemDef {
                name: "Elmo di cuoio",
                slot: Slot::Helmet,
                health: 50.0,
                power: 0.05,
                speed: 0.0,
                spells: HELMET,
            },
            Self::PlateHelmet => ItemDef {
                name: "Elmo di piastre",
                slot: Slot::Helmet,
                health: 150.0,
                power: 0.0,
                speed: 0.0,
                spells: HELMET,
            },
            Self::LeatherJacket => ItemDef {
                name: "Giacca di cuoio",
                slot: Slot::Armor,
                health: 100.0,
                power: 0.1,
                speed: 0.0,
                spells: ARMOR,
            },
            Self::PlateArmor => ItemDef {
                name: "Corazza di piastre",
                slot: Slot::Armor,
                health: 300.0,
                power: 0.0,
                speed: 0.0,
                spells: ARMOR,
            },
            Self::LeatherBoots => ItemDef {
                name: "Stivali di cuoio",
                slot: Slot::Shoes,
                health: 30.0,
                power: 0.0,
                speed: 0.1,
                spells: SHOES,
            },
            Self::PlateBoots => ItemDef {
                name: "Stivali di piastre",
                slot: Slot::Shoes,
                health: 100.0,
                power: 0.0,
                speed: 0.0,
                spells: SHOES,
            },
        }
    }
}
