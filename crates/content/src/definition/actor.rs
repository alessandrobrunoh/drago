use bevy::prelude::Component;
use serde::{Deserialize, Serialize};

use crate::SpellId;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Faction {
    Player,
    Enemies,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ActorDef {
    pub name: &'static str,
    pub health: f32,
    /// What spells cost. Only for players: enemies cast for free.
    pub mana: f32,
    pub power: f32,
    /// Tiles per second, without buffs.
    pub speed: f32,
    /// Size of the body on the ground.
    pub radius: f32,
    pub faction: Faction,
    /// Spells in order of preference. The player's depend on the equipment.
    pub spells: &'static [SpellId],
}

impl ActorDef {
    pub(crate) const PLAYER: Self = Self {
        name: "",
        health: 0.0,
        mana: 0.0,
        power: 0.0,
        speed: 0.0,
        radius: 0.35,
        faction: Faction::Player,
        spells: &[],
    };

    pub(crate) const ENEMY: Self = Self {
        faction: Faction::Enemies,
        ..Self::PLAYER
    };

    pub(crate) const fn check(&self) {
        assert!(self.health > 0.0, "the health must be more than zero");
        assert!(
            matches!(self.faction, Faction::Player) || !self.spells.is_empty(),
            "an enemy needs at least one spell"
        );
    }
}
