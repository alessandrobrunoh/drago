//! The Gold that an enemy leaves on the ground: a small pile that goes to the
//! first who walks by, with no click. It is never shared.

use bevy::{platform::collections::HashMap, prelude::*};
use bevy_replicon::prelude::Replicated;
use serde::{Deserialize, Serialize};

use crate::{
    actors::{Player, Position},
    combat::{damage::Dead, knocked_out::KnockedOut},
    config::{PILE_DELAY, PILE_REACH},
    gold::{Gold, GoldReason, Ledger},
    state::AppState,
    world::grid::{Map, tile_of},
};

/// A pile on the ground. Its amount never changes: whoever takes it, takes it
/// all.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GoldPile {
    pub amount: u64,
}

/// What only the server knows of a pile.
#[derive(Component, Clone, Copy, Debug)]
pub struct PileClock {
    /// Seconds before it is lost.
    left: f32,
    /// Seconds before it can be picked up.
    wait: f32,
}

impl PileClock {
    pub fn left(&self) -> f32 {
        self.left
    }

    /// The pile cannot be reached any more: it goes away in this same step.
    pub(crate) fn expire(&mut self) {
        self.left = 0.0;
    }
}

/// A pile that lasts this many seconds.
pub fn bundle(amount: u64, position: Vec2, left: f32) -> impl Bundle {
    (
        GoldPile { amount },
        PileClock {
            left,
            wait: PILE_DELAY,
        },
        Position(position),
        Replicated,
        DespawnOnExit(AppState::Playing),
    )
}

/// Who can pick something up: alive and standing, on foot or riding.
type Walkers<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Player,
        &'static Position,
        &'static mut Gold,
    ),
    (Without<Dead>, Without<KnockedOut>),
>;

/// The piles that can be picked up, by their tile.
type Ready = HashMap<IVec2, Vec<(Entity, Vec2, u64)>>;

/// For each pile that somebody reaches: the distance, the number and the entity
/// of the nearest one, and the amount.
type Winners = HashMap<Entity, (f32, u64, Entity, u64)>;

/// Counts the time of the piles and gives each one to the nearest player within
/// its reach. Every player looks only at the tiles around: the piles are never
/// compared with all the players.
pub(super) fn tend_piles(
    mut commands: Commands,
    time: Res<Time>,
    map: Res<Map>,
    mut ledger: ResMut<Ledger>,
    mut piles: Query<(Entity, &GoldPile, &Position, &mut PileClock)>,
    mut players: Walkers,
    mut ready: Local<Ready>,
    mut winners: Local<Winners>,
) {
    ready.clear();
    winners.clear();
    let seconds = time.delta_secs();
    for (entity, pile, position, mut clock) in &mut piles {
        clock.left -= seconds;
        clock.wait -= seconds;
        if clock.left <= 0.0 {
            ledger.count(GoldReason::Expired, pile.amount);
            commands.entity(entity).despawn();
        } else if clock.wait <= 0.0 {
            let here = (entity, position.0, pile.amount);
            ready.entry(tile_of(position.0)).or_default().push(here);
        }
    }
    if ready.is_empty() {
        return;
    }
    for (walker, player, position, _) in &players {
        let tile = tile_of(position.0);
        for x in -PILE_REACH..=PILE_REACH {
            for y in -PILE_REACH..=PILE_REACH {
                let Some(here) = ready.get(&(tile + IVec2::new(x, y))) else {
                    continue;
                };
                for &(pile, at, amount) in here {
                    let found = (position.0.distance(at), player.id, walker, amount);
                    let is_nearer = winners
                        .get(&pile)
                        .is_none_or(|best| (found.0, found.1) < (best.0, best.1));
                    // Not through a wall, nor up or down a cliff.
                    if is_nearer && !map.has_barrier(position.0, at) {
                        winners.insert(pile, found);
                    }
                }
            }
        }
    }
    for (&pile, &(_, _, walker, amount)) in winners.iter() {
        if let Ok((.., mut gold)) = players.get_mut(walker) {
            gold.add(amount);
            commands.entity(pile).despawn();
        }
    }
}
