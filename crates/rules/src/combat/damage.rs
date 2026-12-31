//! Health and death. How much a blow takes away is in [`super::effects`].

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::{knocked_out::KnockedOut, pvp_fight::PvpFight, recap::DamageLedger};
use crate::{
    actors::Player,
    battle::Team,
    config::{KO_PVP_TIME, KO_TIME},
};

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

/// Sent once when a character dies. Not for who is only on the ground: see
/// [`KnockedOut`].
#[derive(Message, Clone, Copy, Debug)]
pub struct Died(pub Entity);

type Failing<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Health,
        Has<Player>,
        Has<Team>,
        Option<&'static DamageLedger>,
        Has<PvpFight>,
    ),
    (Changed<Health>, Without<Dead>),
>;

/// Without health enemies die. A player dies when another one took the last of
/// it, or in a battle, and otherwise is only knocked out.
pub(crate) fn mark_dead(
    mut commands: Commands,
    characters: Failing,
    mut deaths: MessageWriter<Died>,
    mut history: MessageWriter<super::history::Defeat>,
    people: Query<(&Player, &crate::items::inventory::Inventory)>,
) {
    for (entity, health, is_player, is_in_battle, ledger, is_against_players) in &characters {
        if health.current > 0.0 {
            continue;
        }
        let is_killed = ledger.is_some_and(DamageLedger::killed_by_player);
        if is_player && !is_in_battle && !is_killed {
            let left = if is_against_players {
                KO_PVP_TIME
            } else {
                KO_TIME
            };
            commands.entity(entity).insert((Dead, KnockedOut { left }));
        } else {
            if is_player {
                super::history::record(
                    &mut history,
                    &people,
                    entity,
                    ledger.and_then(DamageLedger::fatal_author),
                );
            }
            commands.entity(entity).insert(Dead);
            deaths.write(Died(entity));
        }
    }
}
