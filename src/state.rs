//! Screens of the game.

use bevy::prelude::*;

/// Death is not a screen: the world goes on while the player waits to come back.
#[derive(States, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AppState {
    #[default]
    Menu,
    Playing,
}
