//! What a player reads on the ground, or dead: what brought them down, and the
//! button to come back.

mod death_window;
mod draw;

use bevy::prelude::*;

pub use death_window::DeathWindow;

use crate::{render::DrawSet, state::AppState};

pub struct DeathPlugin;

impl Plugin for DeathPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<DeathWindow>().add_systems(
            Update,
            (draw::draw, draw::write_times)
                .chain()
                .after(DrawSet::Input)
                .run_if(in_state(AppState::Playing)),
        );
    }
}
