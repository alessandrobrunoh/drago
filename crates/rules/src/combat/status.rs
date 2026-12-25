//! Buffs, debuffs, stuns and cleanse.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::definition::StatusDef;
use crate::config::STUN_IMMUNITY;

/// Limits of the sum of the damage changes, so that nobody becomes invulnerable.
const LOWEST_CHANGE: f32 = -0.75;
const HIGHEST_CHANGE: f32 = 2.0;
/// Slows never stop a character: only stuns do.
const LOWEST_SPEED: f32 = 0.2;

/// Sends a status as its place in the list of all of them.
pub(super) mod by_number {
    use serde::{Deserialize, Deserializer, Serializer, de::Error};

    use super::super::{definition::StatusDef, spells::STATUSES};

    pub fn serialize<S: Serializer>(
        def: &&'static StatusDef,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        let number = STATUSES.iter().position(|other| other.name == def.name);
        let number = number.ok_or_else(|| serde::ser::Error::custom("a status not in the list"))?;
        serializer.serialize_u8(number as u8)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<&'static StatusDef, D::Error> {
        let number = u8::deserialize(deserializer)?;
        STATUSES
            .get(usize::from(number))
            .copied()
            .ok_or_else(|| D::Error::custom("unknown status"))
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct ActiveStatus {
    #[serde(with = "by_number")]
    pub def: &'static StatusDef,
    pub remaining: f32,
}

#[derive(Component, Clone, Debug, Default, Serialize, Deserialize)]
pub struct Statuses {
    active: Vec<ActiveStatus>,
    stun_immunity: f32,
}

impl Statuses {
    /// Adds a status, or restarts its duration if it is already active.
    /// Returns whether the target did not have it before: false when it was
    /// only renewed, or when the target is immune.
    pub fn apply(&mut self, def: &'static StatusDef) -> bool {
        if def.stun && (self.stun_immunity > 0.0 || self.is_stunned()) {
            return false;
        }
        if let Some(status) = self.active.iter_mut().find(|s| s.def.name == def.name) {
            status.remaining = def.duration;
            return false;
        }
        self.active.push(ActiveStatus {
            def,
            remaining: def.duration,
        });
        true
    }

    /// Removes every debuff and keeps the buffs.
    pub fn cleanse(&mut self) {
        self.remove(|status| status.def.is_debuff);
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn tick(&mut self, seconds: f32) {
        self.stun_immunity = (self.stun_immunity - seconds).max(0.0);
        for status in &mut self.active {
            status.remaining -= seconds;
        }
        self.remove(|status| status.remaining <= 0.0);
    }

    /// A stun that ends in any way leaves a short immunity.
    fn remove(&mut self, should_go: impl Fn(&ActiveStatus) -> bool) {
        let was_stunned = self.is_stunned();
        self.active.retain(|status| !should_go(status));
        if was_stunned && !self.is_stunned() {
            self.stun_immunity = STUN_IMMUNITY;
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = &ActiveStatus> {
        self.active.iter()
    }

    pub fn is_stunned(&self) -> bool {
        self.active.iter().any(|status| status.def.stun)
    }

    pub fn dealt_multiplier(&self) -> f32 {
        self.multiplier(|def| def.dealt)
    }

    pub fn taken_multiplier(&self) -> f32 {
        self.multiplier(|def| def.taken)
    }

    pub fn speed_multiplier(&self) -> f32 {
        let change: f32 = self.active.iter().map(|status| status.def.speed).sum();
        (1.0 + change).max(LOWEST_SPEED)
    }

    fn multiplier(&self, field: impl Fn(&StatusDef) -> f32) -> f32 {
        let change: f32 = self.active.iter().map(|status| field(status.def)).sum();
        1.0 + change.clamp(LOWEST_CHANGE, HIGHEST_CHANGE)
    }
}

/// Clocks run without marking a change: see [`crate::net`].
pub(crate) fn tick_statuses(time: Res<Time>, mut statuses: Query<&mut Statuses>) {
    for mut statuses in &mut statuses {
        if !statuses.active.is_empty() || statuses.stun_immunity > 0.0 {
            statuses.bypass_change_detection().tick(time.delta_secs());
        }
    }
}
