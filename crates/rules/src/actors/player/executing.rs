use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// Finishing a player on the ground. Everybody sees it over their head.
#[derive(Component, Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Executing {
    #[entities]
    pub target: Entity,
    /// Seconds gone by. Clients count them on their own.
    pub elapsed: f32,
    /// Where it began: moving away starts over.
    #[serde(skip)]
    pub from: Vec2,
}
