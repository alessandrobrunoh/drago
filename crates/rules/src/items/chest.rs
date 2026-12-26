//! The dragon's chest: closed while the dragon lives, refilled at every
//! victory. Its content is the same for everybody: who comes first, takes.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::{catalog::ItemId, inventory::Item};
use crate::{
    actors::{
        Position,
        dragon::{DragonPhase, DragonState},
    },
    config::{CHEST_SLOTS, CUB_CHANCE},
    world::{grid::Map, random::Rng},
};

/// Walking farther than this closes the window.
const WALK_AWAY: f32 = 4.0;

#[derive(Resource, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chest {
    pub items: [Option<Item>; CHEST_SLOTS],
    pub is_unlocked: bool,
}

/// The player is looking into the chest. It stays usable even if the dragon
/// comes back, until the player closes it or walks away.
#[derive(Component, Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct AtChest;

impl Chest {
    /// The Dragon Spear, two random pieces and, rarely, a cub of Vharok replace
    /// whatever was left.
    pub fn refill(&mut self, rng: &mut Rng) {
        self.items = [None; CHEST_SLOTS];
        self.items[0] = Some(Item::new(ItemId::DragonSpear));
        for slot in &mut self.items[1..3] {
            *slot = Some(Item::new(rng.pick(&ItemId::PIECES)));
        }
        if rng.unit() < CUB_CHANCE {
            self.items[3] = Some(Item::new(ItemId::VharokCub));
        }
    }
}

pub(super) fn follow_dragon(
    dragon: Res<DragonState>,
    mut last: Local<DragonPhase>,
    mut chest: ResMut<Chest>,
    mut rng: ResMut<Rng>,
) {
    if *last == dragon.phase {
        return;
    }
    match dragon.phase {
        DragonPhase::Gone => {
            chest.refill(&mut rng);
            chest.is_unlocked = true;
        }
        DragonPhase::Alive => chest.is_unlocked = false,
        DragonPhase::Dying | DragonPhase::Warning => {}
    }
    *last = dragon.phase;
}

pub(super) fn close_when_far(
    mut commands: Commands,
    map: Res<Map>,
    players: Query<(Entity, &Position), With<AtChest>>,
) {
    for (entity, position) in &players {
        if position.0.distance(map.arena.chest) > WALK_AWAY {
            commands.entity(entity).remove::<AtChest>();
        }
    }
}
