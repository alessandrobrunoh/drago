use bevy::prelude::*;

use crate::config::REVIVE_GRACE;

/// Just got up: the enemies do not attack yet. Players do.
#[derive(Component, Clone, Copy, Debug)]
pub struct RevivedGrace(pub f32);

impl Default for RevivedGrace {
    fn default() -> Self {
        Self(REVIVE_GRACE)
    }
}
