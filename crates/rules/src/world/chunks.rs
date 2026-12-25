//! Keeps only the chunks around the players active, to limit what exists at once.

use bevy::{platform::collections::HashSet, prelude::*};

use super::grid::chunk_of;
use crate::{
    actors::{Player, Position},
    config::ACTIVE_CHUNK_RADIUS,
};

#[derive(Resource, Default, Debug)]
pub struct ActiveChunks {
    chunks: HashSet<IVec2>,
    /// Chunks with at least one player.
    centers: HashSet<IVec2>,
}

impl ActiveChunks {
    pub fn contains(&self, position: Vec2) -> bool {
        self.chunks.contains(&chunk_of(position))
    }
}

/// Chunks that must exist around someone standing in `center`.
pub fn chunks_around(center: IVec2) -> impl Iterator<Item = IVec2> {
    let side = -ACTIVE_CHUNK_RADIUS..=ACTIVE_CHUNK_RADIUS;
    side.clone()
        .flat_map(move |y| side.clone().map(move |x| center + IVec2::new(x, y)))
}

/// Sent when a chunk enters or leaves the areas around the players.
#[derive(Message, Clone, Copy, Debug)]
pub struct ChunkChanged {
    pub chunk: IVec2,
    pub active: bool,
}

pub(super) fn update_active_chunks(
    players: Query<&Position, With<Player>>,
    mut active: ResMut<ActiveChunks>,
    mut changes: MessageWriter<ChunkChanged>,
) {
    let centers: HashSet<IVec2> = players
        .iter()
        .map(|position| chunk_of(position.0))
        .collect();
    if centers == active.centers {
        return;
    }
    let wanted: HashSet<IVec2> = centers.iter().copied().flat_map(chunks_around).collect();
    for &chunk in active.chunks.difference(&wanted) {
        changes.write(ChunkChanged {
            chunk,
            active: false,
        });
    }
    for &chunk in wanted.difference(&active.chunks) {
        changes.write(ChunkChanged {
            chunk,
            active: true,
        });
    }
    active.chunks = wanted;
    active.centers = centers;
}
