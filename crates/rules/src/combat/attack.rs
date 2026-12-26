//! The blow that a character repeats on its own, without spending mana.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::definition::AttackDef;

/// Weapon with which the character strikes: that in the hands of a player, or
/// the claws of an enemy. Without it there is no auto attack.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct Arms(pub Option<AttackDef>);

/// Who the character strikes as soon as it can. Orders and enemy AI choose it
/// at every step, and bring the character close enough.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AutoAttack {
    pub target: Option<Entity>,
    /// Seconds before the next blow, with a normal attack speed.
    pub(super) wait: f32,
}

/// Strikes the chosen targets that are within reach.
pub(super) fn strike() {}
