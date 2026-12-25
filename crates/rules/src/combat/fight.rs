//! Which players are fighting, and the health that comes back in peace.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::{
    damage::{Dead, Health},
    definition::Side,
};
use crate::config::{COMBAT_TIME, HEALTH_PER_SECOND};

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
#[derive(Component, Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct InCombat;

/// Clocks of a player's fights. Clients only know [`InCombat`].
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct Fight {
    /// Seconds since the last blow.
    peace: f32,
    /// Seconds since health came back for the last time.
    rest: f32,
    /// Who hurt the player last, until the fight ends.
    pub foe: Option<Entity>,
}

pub(super) fn remember_blows(
    mut commands: Commands,
    mut blows: MessageReader<Blow>,
    mut players: Query<&mut Fight>,
) {
    for blow in blows.read().filter(|blow| blow.side == Side::Hostile) {
        for (player, foe) in [(blow.author, None), (blow.target, Some(blow.author))] {
            if let Ok(mut fight) = players.get_mut(player) {
                fight.peace = 0.0;
                fight.foe = foe.or(fight.foe);
                commands.entity(player).insert(InCombat);
            }
        }
    }
}

pub(super) fn recover(
    mut commands: Commands,
    time: Res<Time>,
    mut players: Query<(Entity, &mut Fight, &mut Health, Has<InCombat>), Without<Dead>>,
) {
    for (entity, mut fight, mut health, is_fighting) in &mut players {
        if is_fighting {
            fight.peace += time.delta_secs();
            if fight.peace >= COMBAT_TIME {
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
        }
    }
}
