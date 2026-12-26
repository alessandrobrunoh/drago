//! The lighthouse without light. Who is in the dark is really hidden: not even
//! the client of another player knows that they are there.
//!
//! * [`light`]: what shines, who is in the light and who sees whom;
//! * [`braziers`]: people light them and put them out;
//! * [`senses`]: how the small enemies notice people, and the snuffers;
//! * [`great_moth`]: the boss, which lives for the light.

pub mod braziers;
pub mod great_moth;
pub mod light;
pub mod senses;

pub use light::{Light, Lights, Shade, is_dark};

use bevy::prelude::*;

use super::doors;
use crate::{GameSet, actors::player};

pub(super) fn build(app: &mut App) {
    app.add_systems(
        FixedUpdate,
        (
            (
                braziers::furnish,
                senses::awaken,
                great_moth::awaken,
                senses::sense,
                senses::run_errands,
            )
                .chain()
                .in_set(GameSet::World),
            light::lose_sight
                .before(player::follow_orders)
                .in_set(GameSet::Decide),
            braziers::tend
                .after(doors::go_through)
                .in_set(GameSet::Decide),
            great_moth::think.in_set(GameSet::Decide),
            (
                great_moth::beat_wings,
                great_moth::fall,
                light::kindle,
                light::cast_shadows,
            )
                .chain()
                .in_set(GameSet::Aftermath),
        ),
    );
}
