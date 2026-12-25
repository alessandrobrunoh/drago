//! Spells, statuses, damage and death.

use bevy::prelude::*;

pub mod cast;
pub mod damage;
pub mod definition;
pub mod fight;
pub mod shapes;
pub mod spells;
pub mod status;

use crate::GameSet;

pub struct CombatPlugin;

impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<cast::CastRequest>()
            .add_message::<cast::CombatEvent>()
            .add_message::<damage::Died>()
            .add_message::<fight::Blow>()
            .add_systems(
                FixedUpdate,
                (
                    status::tick_statuses,
                    cast::tick_cooldowns,
                    cast::start_casts,
                    cast::progress_casts,
                    cast::run_spells,
                    fight::remember_blows,
                    damage::mark_dead,
                    fight::recover,
                )
                    .chain()
                    .in_set(GameSet::Combat),
            );
    }
}
