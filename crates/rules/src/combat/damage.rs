//! Health and death. How much a blow takes away is in [`super::effects`].

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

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

/// The character has no health left and can no longer act or be hit.
#[derive(Component, Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Dead;

/// The character ignores hostile effects, like the dragon seen from outside its
/// arena, or a player in the city.
#[derive(Component, Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Shielded;

/// Sent once when a character runs out of health.
#[derive(Message, Clone, Copy, Debug)]
pub struct Died(pub Entity);

pub(crate) fn mark_dead(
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
