use bevy::prelude::*;

/// How the window of who is down is shown.
#[derive(Resource, Default)]
pub struct DeathWindow {
    /// Reduced, to look at the field.
    pub is_small: bool,
    pub(super) confirming_death: bool,
}
