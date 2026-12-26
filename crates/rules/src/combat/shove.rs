//! Pushes, pulls and dashes: movements that nobody walks.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::definition::Motion;
use crate::world::grid::Map;

/// Longest time for which a push or a pull takes the control away.
pub const LONGEST_SHOVE: f32 = 0.3;

/// The character is being moved, by someone else or by its own spell. It ends
/// against the first obstacle.
#[derive(Component, Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Shove {
    /// Tiles per second.
    pub velocity: Vec2,
    /// Seconds before it ends.
    pub left: f32,
    /// Cast that started it, for the dashes. `None` when someone else pushes.
    pub dash: Option<u32>,
}

impl Shove {
    /// Someone else moves the character by some tiles.
    pub fn forced(direction: Vec2, tiles: f32, seconds: f32) -> Self {
        Self {
            velocity: direction * tiles / seconds,
            left: seconds,
            dash: None,
        }
    }

    /// The character moves with its own spell.
    pub fn dash(direction: Vec2, tiles: f32, seconds: f32, cast: u32) -> Self {
        Self {
            dash: Some(cast),
            ..Self::forced(direction, tiles, seconds)
        }
    }

    pub fn is_forced(&self) -> bool {
        self.dash.is_none()
    }
}

/// Moves a character as its own spell asks, starting from where it stands.
pub(super) fn leap(
    _commands: &mut Commands,
    _map: &Map,
    _who: Entity,
    _from: Vec2,
    _direction: Vec2,
    _motion: Motion,
    _cast: u32,
) {
}

/// Moves who is pushed, pulled or dashing, up to the first obstacle.
pub(super) fn move_shoved() {}
