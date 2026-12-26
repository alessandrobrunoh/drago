//! What keeps a fight fair when many are against few. Only between players: the
//! dragon would become tougher when a group faces it.
//!
//! * Focus Fire: who is hit by many people takes less damage.
//! * Escalation: a blow that takes many people hurts more.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::config::{
    ESCALATION_FROM, ESCALATION_MOST, ESCALATION_STEP, FOCUS_FROM, FOCUS_MOST, FOCUS_STEP,
    FOCUS_TIME,
};

/// Players who hit this one a short time ago, with the seconds left before each
/// of them is forgotten.
#[derive(Component, Clone, Debug, Default)]
pub struct Assailants(Vec<(Entity, f32)>);

impl Assailants {
    /// Remembers a direct hit. Damage over time does not count.
    pub(super) fn remember(&mut self, author: Entity) {
        match self.0.iter_mut().find(|(other, _)| *other == author) {
            Some((_, left)) => *left = FOCUS_TIME,
            None => self.0.push((author, FOCUS_TIME)),
        }
    }

    pub fn count(&self) -> usize {
        self.0.len()
    }
}

/// How many people are hitting this player: everybody can see it.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Focused(pub u8);

impl Focused {
    /// Share of the damage that this player avoids.
    pub fn avoided(&self) -> f32 {
        1.0 - focus_multiplier(usize::from(self.0))
    }
}

/// Damage that gets through to someone hit by this many people.
pub fn focus_multiplier(assailants: usize) -> f32 {
    1.0 - share(assailants, FOCUS_FROM, FOCUS_STEP, FOCUS_MOST)
}

/// Damage of a blow that takes this many people at once.
pub fn escalation_multiplier(people: usize) -> f32 {
    1.0 + share(people, ESCALATION_FROM, ESCALATION_STEP, ESCALATION_MOST)
}

/// The person number `from` is the first that adds something.
fn share(people: usize, from: usize, step: f32, most: f32) -> f32 {
    ((people + 1).saturating_sub(from) as f32 * step).min(most)
}

pub(super) fn forget_assailants(
    time: Res<Time>,
    mut players: Query<(&mut Assailants, &mut Focused)>,
) {
    for (mut assailants, mut focused) in &mut players {
        if !assailants.0.is_empty() {
            assailants.0.retain_mut(|(_, left)| {
                *left -= time.delta_secs();
                *left > 0.0
            });
        }
        focused.set_if_neq(Focused(assailants.count() as u8));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_start_from_the_third_person_and_stop_growing() {
        for (people, focus, escalation) in [
            (0, 1.0, 1.0),
            (2, 1.0, 1.0),
            (3, 0.95, 1.05),
            (4, 0.9, 1.1),
            (7, 0.75, 1.25),
            (8, 0.7, 1.25),
            (20, 0.7, 1.25),
        ] {
            assert!((focus_multiplier(people) - focus).abs() < 0.001, "{people}");
            assert!(
                (escalation_multiplier(people) - escalation).abs() < 0.001,
                "{people}"
            );
        }
    }
}
