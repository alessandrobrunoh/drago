//! Items lying on the ground.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::{catalog::ItemId, inventory::Item};
use crate::{
    actors::Position,
    config::{DROP_CHANCE, WOLF_CHANCE},
    dungeons::Slot,
    world::{
        chunks::{ActiveChunks, ChunkChanged},
        random::Rng,
    },
};

/// An item left by an enemy, until someone picks it up.
#[derive(Component, Clone, Copy, Debug, Serialize, Deserialize)]
pub struct GroundItem(pub Item);

/// What a small enemy leaves: a piece of plate equipment, a frost wolf, both
/// or, most of the time, nothing.
pub fn loot(rng: &mut Rng) -> [Option<ItemId>; 2] {
    let plate = (rng.unit() < DROP_CHANCE).then(|| rng.pick(&ItemId::PLATE));
    let wolf = (rng.unit() < WOLF_CHANCE).then_some(ItemId::FrostWolf);
    [plate, wolf]
}

/// Items vanish together with their part of the map. Those in a dungeon stay
/// until it closes.
pub(super) fn remove_far_items(
    mut commands: Commands,
    mut changes: MessageReader<ChunkChanged>,
    active: Res<ActiveChunks>,
    items: Query<(Entity, &Position), With<GroundItem>>,
) {
    if changes.read().any(|change| !change.active) {
        for (entity, position) in &items {
            if !active.contains(position.0) && Slot::at(position.0).is_none() {
                commands.entity(entity).despawn();
            }
        }
    }
}
