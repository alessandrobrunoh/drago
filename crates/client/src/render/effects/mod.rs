//! Animations of the spells, particles, projectiles and floating numbers. They
//! follow what happened and never decide it.
//!
//! All but the numbers is painted in the scene, on its [`Canvas`]: `live` paints
//! what lasts, from the state of the spells, and `spells` what happens at once,
//! which then lives in the `swarm`.
//!
//! [`Canvas`]: super::scene::effects::Canvas

mod ambient;
mod armorer;
mod brush;
mod gains;
mod heads;
mod kits;
mod live;
mod numbers;
mod runic;
mod spells;
mod stage;
mod steel;
mod swarm;
mod tailor;
#[cfg(test)]
mod tests;
mod zones;

pub use stage::flight_time;

use bevy::prelude::*;

use super::DrawSet;
use crate::state::AppState;
use ambient::{ambient, animals_come_and_go, mark_clicks, raise_dust};
use gains::{move_gains, show_gains};
use numbers::{move_numbers, show_numbers};
use swarm::{Swarm, stir, sweep_away};

pub struct EffectsPlugin;

impl Plugin for EffectsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Swarm>()
            .add_systems(OnExit(AppState::Playing), sweep_away)
            .add_systems(
                Update,
                (
                    (
                        spells::show_steps,
                        live::draw_live,
                        heads::show_states,
                        spells::show_attacks,
                        spells::show_movements,
                        show_numbers,
                        show_gains,
                        mark_clicks,
                        raise_dust,
                        animals_come_and_go,
                        ambient,
                    ),
                    (stir, move_numbers, move_gains),
                )
                    .chain()
                    .in_set(DrawSet::Effects),
            );
    }
}
