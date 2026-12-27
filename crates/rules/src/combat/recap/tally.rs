use bevy::prelude::*;

use crate::combat::effects::Cause;

/// Something that the recap counts. Only for the rules.
#[derive(Message, Clone, Copy, Debug)]
pub(crate) enum Tally {
    Damage {
        /// It may be gone, when a status is still working.
        author: Entity,
        target: Entity,
        cause: Cause,
        /// Stopped by the shields.
        shielded: f32,
        /// Stopped by defences, parries and the like.
        stopped: f32,
        /// Health really lost.
        taken: f32,
        /// It took the last health of the target.
        is_fatal: bool,
    },
    Heal {
        target: Entity,
        amount: f32,
    },
}
