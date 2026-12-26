//! Mana: what spells cost to the players. Who does not have this component, like
//! enemies and dragon, casts for free.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::{damage::Dead, fight::InCombat, spells::SpellId};
use crate::{
    actors::ActorKind,
    config::{MANA_IN_COMBAT, MANA_IN_PEACE},
};

#[derive(Component, Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mana {
    pub current: f32,
    pub max: f32,
}

impl Default for Mana {
    /// As much as a player can have.
    fn default() -> Self {
        let max = ActorKind::Player.def().mana;
        Self { current: max, max }
    }
}

impl Mana {
    pub fn fraction(&self) -> f32 {
        (self.current / self.max).clamp(0.0, 1.0)
    }

    pub fn affords(&self, spell: SpellId) -> bool {
        self.current >= spell.def().mana
    }

    pub(super) fn pay(&mut self, spell: SpellId) {
        self.current = (self.current - spell.def().mana).max(0.0);
    }
}

/// Mana always comes back, faster in peace. Like the cooldowns it does so on
/// each computer, without marking a change: see [`crate::net`].
pub(crate) fn recover_mana(
    time: Res<Time>,
    mut players: Query<(&mut Mana, Has<InCombat>), Without<Dead>>,
) {
    for (mut mana, is_fighting) in &mut players {
        let speed = if is_fighting {
            MANA_IN_COMBAT
        } else {
            MANA_IN_PEACE
        };
        let mana = mana.bypass_change_detection();
        mana.current = (mana.current + speed * time.delta_secs()).min(mana.max);
    }
}
