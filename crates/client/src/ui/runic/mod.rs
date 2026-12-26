//! Shared wiring for the runic inspection, socketing and HUD features.

mod hud;
mod inspection;
mod socket;

use bevy::prelude::*;

use crate::{
    items::catalog::Rune,
    render::DrawSet,
    state::AppState,
};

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
            .init_resource::<inspection::InspectionView>()
            .add_systems(
                Update,
                (
                    socket::update_dialog,
                    socket::rebuild_dialog,
                    inspection::request,
                    inspection::receive,
                    inspection::rebuild,
                    hud::update,
                )
                    .chain()
                    .after(DrawSet::Input)
                    .run_if(in_state(AppState::Playing)),
            )
            .add_systems(
                OnEnter(AppState::Playing),
                (hud::spawn, inspection::reset),
            )
            .add_systems(OnExit(AppState::Playing), socket::reset);
    }
}
