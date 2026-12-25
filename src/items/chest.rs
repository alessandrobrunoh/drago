//! The dragon's chest: closed while the dragon lives, refilled at every victory.

use bevy::prelude::*;

use super::{catalog::ItemId, inventory::Item};
use crate::{
    actors::{
        Player, Position,
        dragon::{DragonPhase, DragonState},
    },
    config::CHEST_SLOTS,
    world::{grid::Map, random::Rng},
};

/// Walking farther than this closes the window.
const WALK_AWAY: f32 = 4.0;

#[derive(Resource, Clone, Debug, Default)]
pub struct Chest {
    pub items: [Option<Item>; CHEST_SLOTS],
    pub is_unlocked: bool,
    /// Stays usable even if the dragon comes back, until it is closed.
    pub is_window_open: bool,
}

impl Chest {
    /// Returns false when the chest is locked.
    pub fn open_window(&mut self) -> bool {
        self.is_window_open |= self.is_unlocked;
        self.is_window_open
    }

    pub fn close_window(&mut self) {
        self.is_window_open = false;
    }

    /// The Dragon Spear and two random pieces replace whatever was left.
    pub fn refill(&mut self, rng: &mut Rng) {
        self.items = [None; CHEST_SLOTS];
        self.items[0] = Some(Item::new(ItemId::DragonSpear));
        for slot in &mut self.items[1..3] {
            *slot = Some(Item::new(rng.pick(&ItemId::PIECES)));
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
    map: Res<Map>,
    player: Single<&Position, With<Player>>,
    mut chest: ResMut<Chest>,
) {
    if chest.is_window_open && player.0.distance(map.arena.chest) > WALK_AWAY {
        chest.close_window();
    }
}
