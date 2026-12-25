//! Keeps only the chunks around the player active, to limit what exists at once.

use bevy::{platform::collections::HashSet, prelude::*};

use super::grid::chunk_of;
use crate::{
    actors::{Player, Position},
    config::ACTIVE_CHUNK_RADIUS,
};

#[derive(Resource, Default, Debug)]
pub struct ActiveChunks {
    chunks: HashSet<IVec2>,
}

impl ActiveChunks {
    pub fn contains(&self, position: Vec2) -> bool {
        self.contains_chunk(chunk_of(position))
    }

    pub fn contains_chunk(&self, chunk: IVec2) -> bool {
        self.chunks.contains(&chunk)
    }

    pub fn iter(&self) -> impl Iterator<Item = IVec2> {
        self.chunks.iter().copied()
    }
}

/// Sent when a chunk enters or leaves the area around the player.
#[derive(Message, Clone, Copy, Debug)]
pub struct ChunkChanged {
    pub chunk: IVec2,
    pub active: bool,
}

pub(super) fn update_active_chunks(
    player: Single<&Position, With<Player>>,
    mut active: ResMut<ActiveChunks>,
    mut changes: MessageWriter<ChunkChanged>,
    mut last: Local<Option<IVec2>>,
) {
    let center = chunk_of(player.0);
    if *last == Some(center) && !active.chunks.is_empty() {
        return;
    }
    *last = Some(center);
    let side = -ACTIVE_CHUNK_RADIUS..=ACTIVE_CHUNK_RADIUS;
    let wanted: HashSet<IVec2> = side
        .clone()
        .flat_map(|y| side.clone().map(move |x| center + IVec2::new(x, y)))
        .collect();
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
}
