//! The vault of the city: a chest where everybody finds only their own items.
//! What is inside is a part of the [`Inventory`](super::inventory::Inventory).

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{actors::Position, combat::damage::Dead, config::WALK_AWAY, world::grid::Map};

/// The player is looking into the vault. It stays open until the player closes
/// it, walks away or dies.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AtVault;

pub(super) fn close_when_far(
    mut commands: Commands,
    map: Res<Map>,
    players: Query<(Entity, &Position, Has<Dead>), With<AtVault>>,
) {
    for (entity, position, is_dead) in &players {
        let is_near = map
            .city
            .and_then(|city| city.nearest_vault(position.0))
            .is_some_and(|place| position.0.distance(place) <= WALK_AWAY);
        if is_dead || !is_near {
            commands.entity(entity).remove::<AtVault>();
        }
    }
}
