//! The generated map with its high ground, the isometric conversions, the active
//! chunks and the safe zone of the city.

use bevy::prelude::*;

pub mod chunks;
pub mod city;
mod edges;
pub mod generate;
pub mod grid;
pub mod heights;
pub mod island;
pub mod iso;
mod mountains;
pub mod pathfinding;
pub mod random;
pub mod sources;
pub mod territory;

use crate::{GameSet, actors::movement};

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<chunks::ActiveChunks>()
            .add_message::<chunks::ChunkChanged>()
            .add_systems(
                FixedUpdate,
                (
                    chunks::update_active_chunks.in_set(GameSet::World),
                    city::guard_city
                        .in_set(GameSet::Move)
                        .after(movement::separate),
                ),
            );
    }
}
