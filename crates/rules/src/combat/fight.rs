//! Which players are fighting, and the health that comes back in peace.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::{
    damage::{Dead, Health},
    definition::Side,
};
use crate::{
    config::{COMBAT_TIME, HEALTH_PER_SECOND},
    mounts::{Riding, Wounds},
};

/// A spell reached a character. Only for the rules: clients receive
/// [`super::cast::CombatEvent`], which does not say who the author is.
#[derive(Message, Clone, Copy, Debug)]
pub struct Blow {
    pub author: Entity,
    pub target: Entity,
    pub side: Side,
    /// Health really taken away and given back.
    pub lost: f32,
    pub restored: f32,
}

/// The player gave or took a blow a short time ago: spells and equipment cannot
/// change and health does not come back.
#[derive(Component, Clone, Copy, Debug, Serialize, Deserialize)]
pub struct InCombat {
    /// Seconds before the fight ends. They run on each computer, without
    /// marking a change: see [`crate::net`].
    left: f32,
}

impl Default for InCombat {
    /// Right after a blow.
    fn default() -> Self {
        Self { left: COMBAT_TIME }
    }
}

impl InCombat {
    /// Seconds before the fight ends, without other blows.
    pub fn remaining(&self) -> f32 {
        self.left.max(0.0)
    }
}

/// What the server remembers about the fights of a player.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct Fight {
    /// Seconds since health came back for the last time.
    rest: f32,
    /// Who hurt the player last, until the fight ends.
    pub foe: Option<Entity>,
}

pub(crate) fn remember_blows(
    mut commands: Commands,
    mut blows: MessageReader<Blow>,
    mut players: Query<&mut Fight>,
) {
    for blow in blows.read().filter(|blow| blow.side == Side::Hostile) {
        for (player, foe) in [(blow.author, None), (blow.target, Some(blow.author))] {
            if let Ok(mut fight) = players.get_mut(player) {
                fight.foe = foe.or(fight.foe);
                commands.entity(player).insert(InCombat::default());
            }
        }
    }
}

/// On a client only the clock runs: the server says when a fight ends.
pub(crate) fn follow_fights(time: Res<Time>, mut players: Query<&mut InCombat>) {
    for mut combat in &mut players {
        combat.bypass_change_detection().left -= time.delta_secs();
    }
}

type Resting = (
    Entity,
    &'static mut Fight,
    &'static mut Health,
    Option<&'static mut InCombat>,
    Option<&'static mut Riding>,
    &'static mut Wounds,
);

pub(super) fn recover(
    mut commands: Commands,
    time: Res<Time>,
    mut players: Query<Resting, Without<Dead>>,
) {
    for (entity, mut fight, mut health, combat, riding, mut wounds) in &mut players {
        if let Some(mut combat) = combat {
            let combat = combat.bypass_change_detection();
            combat.left -= time.delta_secs();
            if combat.left <= 0.0 {
                *fight = Fight::default();
                commands.entity(entity).remove::<InCombat>();
            }
            continue;
        }
        fight.rest += time.delta_secs();
        // Once per second: every change of health is sent to the clients.
        if fight.rest >= 1.0 {
            fight.rest -= 1.0;
            if health.current < health.max {
                let amount = health.max * HEALTH_PER_SECOND;
                health.heal(amount);
            }
            // The animals recover like their player.
            if let Some(mut riding) = riding
                && riding.health.current < riding.health.max
            {
                let amount = riding.health.max * HEALTH_PER_SECOND;
                riding.health.heal(amount);
            }
            wounds.heal(HEALTH_PER_SECOND);
        }
    }
}
