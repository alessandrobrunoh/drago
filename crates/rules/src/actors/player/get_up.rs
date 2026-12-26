use bevy::prelude::*;

use super::RevivedGrace;
use crate::{
    combat::{
        damage::{Dead, Health},
        knocked_out::KnockedOut,
        pvp_fight::PvpFight,
        recap::{DamageLedger, DamageRecap},
    },
    config::REVIVE_HEALTH,
};

/// Runs the clocks of the ground, of the protection after it and of the fights
/// between players. Who was knocked out long enough gets up where they fell.
pub(crate) fn get_up(
    mut commands: Commands,
    time: Res<Time>,
    mut fallen: Query<(
        Entity,
        &mut KnockedOut,
        &mut Health,
        Option<&mut DamageLedger>,
    )>,
    mut graces: Query<(Entity, &mut RevivedGrace)>,
    mut fights: Query<(Entity, &mut PvpFight)>,
) {
    let seconds = time.delta_secs();
    for (entity, mut grace) in &mut graces {
        grace.0 -= seconds;
        if grace.0 <= 0.0 {
            commands.entity(entity).remove::<RevivedGrace>();
        }
    }
    for (entity, mut fight) in &mut fights {
        fight.left -= seconds;
        if fight.left <= 0.0 {
            commands.entity(entity).remove::<PvpFight>();
        }
    }
    for (entity, mut knocked, mut health, ledger) in &mut fallen {
        // The passing of time is not worth telling the clients.
        let knocked = knocked.bypass_change_detection();
        knocked.left -= seconds;
        if knocked.left > 0.0 {
            continue;
        }
        health.current = health.max * REVIVE_HEALTH;
        if let Some(mut ledger) = ledger {
            *ledger = DamageLedger::default();
        }
        commands
            .entity(entity)
            .remove::<(Dead, KnockedOut, DamageRecap)>()
            .insert(RevivedGrace::default());
    }
}
