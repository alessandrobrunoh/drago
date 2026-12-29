//! The values of a character: base, equipment and effects, in this order.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

pub use drago_content::definition::Stats;

use super::{
    definition::{StatusDef, number},
    status::Statuses,
};

/// Values of a character with its equipment and without effects.
#[derive(Component, Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sheet(pub Stats);

/// One value of a character, to show it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stat {
    Health,
    HealthRegen,
    Mana,
    ManaRegen,
    Damage,
    Healing,
    PhysicalDefence,
    MagicDefence,
    Speed,
    AttackSpeed,
    Threat,
}

impl Stat {
    pub const ALL: [Self; 11] = [
        Self::Health,
        Self::HealthRegen,
        Self::Mana,
        Self::ManaRegen,
        Self::Damage,
        Self::Healing,
        Self::PhysicalDefence,
        Self::MagicDefence,
        Self::Speed,
        Self::AttackSpeed,
        Self::Threat,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Health => "Vita",
            Self::HealthRegen => "Rigenerazione vita",
            Self::Mana => "Mana",
            Self::ManaRegen => "Rigenerazione mana",
            Self::Damage => "Danni",
            Self::Healing => "Cure",
            Self::PhysicalDefence => "Difesa fisica",
            Self::MagicDefence => "Difesa magica",
            Self::Speed => "Movimento",
            Self::AttackSpeed => "Velocità di attacco",
            Self::Threat => "Minaccia",
        }
    }

    pub fn of(self, stats: &Stats) -> f32 {
        match self {
            Self::Health => stats.health,
            Self::HealthRegen => stats.health_regen,
            Self::Mana => stats.mana,
            Self::ManaRegen => stats.mana_regen,
            Self::Damage => stats.damage,
            Self::Healing => stats.healing,
            Self::PhysicalDefence => stats.physical_defence,
            Self::MagicDefence => stats.magic_defence,
            Self::Speed => stats.speed,
            Self::AttackSpeed => stats.attack_speed,
            Self::Threat => stats.threat,
        }
    }

    /// How one level of a status changes it: `0.3` means +30%.
    pub fn change(self, status: &StatusDef) -> f32 {
        match self {
            Self::Damage => status.dealt,
            Self::Healing => status.heal_dealt,
            Self::PhysicalDefence => status.physical_defence,
            Self::MagicDefence => status.magic_defence,
            Self::Speed => status.speed,
            Self::AttackSpeed => status.attack_speed,
            Self::Health => status.max_health,
            Self::ManaRegen => status.mana_regen,
            Self::HealthRegen | Self::Mana | Self::Threat => 0.0,
        }
    }

    /// Its value right now, the one that the rules use.
    pub fn now(self, sheet: &Sheet, statuses: &Statuses) -> f32 {
        self.of(&sheet.0) * statuses.multiplier(self)
    }

    /// A value of a character, as the player reads it.
    pub fn show(self, value: f32) -> String {
        match self {
            Self::Damage | Self::Healing | Self::AttackSpeed | Self::Threat => {
                format!("{:.0}%", value * 100.0)
            }
            Self::HealthRegen => format!("{}% al secondo", number(value * 100.0)),
            Self::ManaRegen => format!("{} al secondo", number(value)),
            Self::PhysicalDefence | Self::MagicDefence => {
                let avoided = (1.0 - defence_multiplier(value)) * 100.0;
                format!("{value:.0} (danni -{avoided:.0}%)")
            }
            Self::Speed => format!("{} caselle al secondo", number(value)),
            Self::Health | Self::Mana => format!("{value:.0}"),
        }
    }

    /// What an item adds, as the player reads it.
    pub fn show_bonus(self, value: f32) -> String {
        match self {
            Self::Damage
            | Self::Healing
            | Self::AttackSpeed
            | Self::Threat
            | Self::Speed
            | Self::HealthRegen => format!("{:+.0}%", value * 100.0),
            Self::ManaRegen => format!("+{} al secondo", number(value)),
            _ => format!("{value:+.0}"),
        }
    }
}

/// Part of the damage that gets through a defence. Each point is worth as much
/// as the one before, and nobody becomes immune.
pub fn defence_multiplier(defence: f32) -> f32 {
    100.0 / (100.0 + defence.max(0.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defence_never_makes_immune() {
        for (defence, left) in [
            (-20.0, 1.0),
            (0.0, 1.0),
            (50.0, 0.667),
            (100.0, 0.5),
            (200.0, 0.333),
        ] {
            let multiplier = defence_multiplier(defence);
            assert!((multiplier - left).abs() < 0.001, "{defence}: {multiplier}");
        }
    }
}
