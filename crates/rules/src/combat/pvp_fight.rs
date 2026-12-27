use bevy::prelude::*;

use crate::config::PVP_MEMORY;

/// The player gave or took a blow of another player a short time ago. Unlike
/// [`InCombat`](super::fight::InCombat), enemies do not count: it decides how
/// long one stays on the ground.
#[derive(Component, Clone, Copy, Debug)]
pub struct PvpFight {
    /// Seconds before it is forgotten.
    pub left: f32,
}

impl Default for PvpFight {
    /// Right after a blow.
    fn default() -> Self {
        Self { left: PVP_MEMORY }
    }
}
