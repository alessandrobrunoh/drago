use bevy::prelude::Component;
use serde::{Deserialize, Serialize};

use super::{AttackDef, Control, GoldRange, Loot, Stats};
use crate::SpellId;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Faction {
    Player,
    Enemies,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ActorDef {
    pub name: &'static str,
    /// Without equipment and without buffs.
    pub stats: Stats,
    /// The player's depends on the weapon.
    pub attack: Option<AttackDef>,
    /// What never works on it.
    pub immune_to: &'static [Control],
    /// Size of the body on the ground.
    pub radius: f32,
    pub faction: Faction,
    /// Spells in order of preference. The player's depend on the equipment.
    pub spells: &'static [SpellId],
    /// What an enemy leaves when it dies.
    pub gold: GoldRange,
    pub loot: &'static [Loot],
    /// What an enemy is worth, shared among those who defeat it.
    pub fame: u32,
}

impl ActorDef {
    pub(crate) const PLAYER: Self = Self {
        name: "",
        stats: Stats::BASE,
        attack: None,
        immune_to: &[],
        radius: 0.35,
        faction: Faction::Player,
        spells: &[],
        gold: GoldRange::NONE,
        loot: &[],
        fame: 0,
    };

    pub(crate) const ENEMY: Self = Self {
        faction: Faction::Enemies,
        ..Self::PLAYER
    };

    pub(crate) const fn check(&self) {
        assert!(self.stats.health > 0.0, "the health must be more than zero");
        assert!(
            matches!(self.faction, Faction::Player) || !self.spells.is_empty(),
            "an enemy needs at least one spell"
        );
        assert!(
            matches!(self.faction, Faction::Player) == self.attack.is_none(),
            "an enemy needs an `attack`, the player has that of the weapon"
        );
        if let Some(attack) = &self.attack {
            attack.check();
        }
        self.gold.check();
        assert!(
            (self.gold.most > 0) == (self.fame > 0),
            "who leaves `gold` gives `fame` too, and nobody else does"
        );
        let mut index = 0;
        while index < self.loot.len() {
            self.loot[index].check();
            index += 1;
        }
        self.gold.check();
        let mut index = 0;
        while index < self.loot.len() {
            self.loot[index].check();
            index += 1;
        }
    }
}
