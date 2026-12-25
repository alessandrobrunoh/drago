//! Health, damage and death. One formula for player, enemies and dragon.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::status::Statuses;

#[derive(Component, Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Health {
    pub current: f32,
    pub max: f32,
}

impl Health {
    pub fn full(max: f32) -> Self {
        Self { current: max, max }
    }

    pub fn fraction(&self) -> f32 {
        (self.current / self.max).clamp(0.0, 1.0)
    }

    pub fn heal(&mut self, amount: f32) {
        self.current = (self.current + amount).min(self.max);
    }

    /// Changes the maximum without healing.
    pub fn set_max(&mut self, max: f32) {
        self.max = max;
        self.current = self.current.min(max);
    }
}

/// Multiplies damage dealt and healing done.
#[derive(Component, Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Power(pub f32);

/// The character has no health left and can no longer act or be hit.
#[derive(Component, Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Dead;

/// The character ignores hostile effects, like the dragon seen from outside its arena.
#[derive(Component, Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Shielded;

pub fn damage_amount(base: f32, power: f32, caster: &Statuses, target: &Statuses) -> f32 {
    base * power * caster.dealt_multiplier() * target.taken_multiplier()
}

/// Sent once when a character runs out of health.
#[derive(Message, Clone, Copy, Debug)]
pub struct Died(pub Entity);

pub(super) fn mark_dead(
    mut commands: Commands,
    characters: Query<(Entity, &Health), (Changed<Health>, Without<Dead>)>,
    mut deaths: MessageWriter<Died>,
) {
    for (entity, health) in &characters {
        if health.current <= 0.0 {
            commands.entity(entity).insert(Dead);
            deaths.write(Died(entity));
        }
    }
}
