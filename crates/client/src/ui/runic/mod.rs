//! Shared wiring for the rune socketing and HUD features.

mod hud;
mod socket;

use bevy::prelude::*;

use crate::{items::catalog::Rune, render::DrawSet, state::AppState};

pub(super) fn rune_name(rune: Rune) -> &'static str {
    match rune {
        Rune::Fire => "Fire",
        Rune::Stone => "Pietra",
        Rune::Holy => "Holy",
    }
}

pub struct RunicUiPlugin;

impl Plugin for RunicUiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<socket::SocketDialog>()
            .add_systems(
                Update,
                (socket::update_dialog, socket::rebuild_dialog, hud::update)
                    .chain()
                    .after(DrawSet::Input)
                    .run_if(in_state(AppState::Playing)),
            )
            .add_systems(OnEnter(AppState::Playing), hud::spawn)
            .add_systems(OnExit(AppState::Playing), socket::reset);
    }
}
