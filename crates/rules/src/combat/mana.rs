//! Mana: what spells cost, to players and enemies alike.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::{
    damage::Dead,
    definition::SpellDef,
    fight::InCombat,
    stats::{Sheet, Stat},
    status::Statuses,
};
use crate::{actors::ActorKind, config::PEACE_MANA};

#[derive(Component, Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mana {
    pub current: f32,
    pub max: f32,
}

impl Mana {
    pub fn full(max: f32) -> Self {
        Self { current: max, max }
    }

    pub fn fraction(&self) -> f32 {
        // Whoever has no mana at all has nothing to miss.
        (self.current / self.max.max(1.0)).clamp(0.0, 1.0)
    }

    pub fn affords(&self, spell: &SpellDef) -> bool {
        self.current >= spell.mana
    }

    pub fn restore(&mut self, amount: f32) {
        self.current = (self.current + amount).min(self.max);
    }

    /// Changes the maximum without giving mana.
    pub fn set_max(&mut self, max: f32) {
        self.max = max;
        self.current = self.current.min(max);
    }

    pub(super) fn pay(&mut self, spell: &SpellDef) {
        self.current = (self.current - spell.mana).max(0.0);
    }
}

type Thirsty<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Mana,
        &'static ActorKind,
        Option<&'static Sheet>,
        Option<&'static Statuses>,
        Has<InCombat>,
    ),
    Without<Dead>,
>;

/// Mana always comes back, faster in peace. Like the cooldowns it does so on
/// each computer, without marking a change: see [`crate::net`].
pub(crate) fn recover_mana(time: Res<Time>, mut characters: Thirsty) {
    let now = time.elapsed();
    if now.as_secs() == (now - time.delta()).as_secs() {
        return;
    }
    for (mut mana, kind, sheet, statuses, is_fighting) in &mut characters {
        // A client does not know what the others wear: it is a little behind
        // until the next cast.
        let stats = sheet.map_or(&kind.def().stats, |sheet| &sheet.0);
        let speed = if is_fighting {
            stats.mana_regen
        } else {
            stats.mana_regen * PEACE_MANA
        };
        let change = statuses.map_or(1.0, |statuses| statuses.multiplier(Stat::ManaRegen));
        mana.bypass_change_detection().restore(speed * change);
    }
}
