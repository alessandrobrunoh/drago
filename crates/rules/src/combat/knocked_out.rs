use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// Defeated by an enemy, not by a player: on the ground until the time runs out,
/// unless somebody finishes them. It comes together with
/// [`Dead`](super::damage::Dead), so that nothing reaches who has it and they can
/// do nothing, but nothing of theirs is lost.
#[derive(Component, Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct KnockedOut {
    /// Seconds before getting up. Clients count them on their own.
    pub left: f32,
}
