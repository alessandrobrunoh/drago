use bevy::prelude::*;

use super::{hold, reforge, repairer, rune_keeper, rune_merchant};
use crate::{render::DrawSet, state::AppState, ui::inventory};

/// They take the place of the window of the crafters: `inventory::use_keys`
/// closes them too.
pub struct ServicesPlugin;

impl Plugin for ServicesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<hold::Holding>()
            .init_resource::<rune_merchant::RuneShelf>()
            .init_resource::<rune_keeper::KeeperChoice>()
            .init_resource::<repairer::RepairChoice>()
            .add_systems(
                Update,
                (
                    rune_merchant::draw,
                    rune_keeper::draw,
                    repairer::draw,
                    hold::advance,
                    (reforge::watch, reforge::advance).chain(),
                )
                    .after(DrawSet::Input)
                    .after(inventory::use_keys)
                    .run_if(in_state(AppState::Playing)),
            );
    }
}
