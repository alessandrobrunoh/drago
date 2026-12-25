//! Items lying on the ground.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::inventory::Item;
use crate::{
    actors::Position,
    world::chunks::{ActiveChunks, ChunkChanged},
};

/// An item left by an enemy, until someone picks it up.
#[derive(Component, Clone, Copy, Debug, Serialize, Deserialize)]
pub struct GroundItem(pub Item);

/// Items vanish together with their part of the map.
pub(super) fn remove_far_items(
    mut commands: Commands,
    mut changes: MessageReader<ChunkChanged>,
    active: Res<ActiveChunks>,
    items: Query<(Entity, &Position), With<GroundItem>>,
) {
    if changes.read().any(|change| !change.active) {
        for (entity, position) in &items {
            if !active.contains(position.0) {
                commands.entity(entity).despawn();
            }
        }
    }
}
