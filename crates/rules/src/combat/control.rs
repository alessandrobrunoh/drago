//! What a character is free to do, and how it gets used to being controlled.

use serde::{Deserialize, Serialize};

use super::{definition::Control, shove::Shove, status::Statuses};
use crate::config::CONTROL_MEMORY;

/// Part of its time for which a control works, the first time and the next ones.
/// After these the character is immune.
const SHARES: [f32; 3] = [1.0, 0.5, 0.25];

/// Kinds of control that are counted, each on its own. Slows are not here,
/// because they do not prevent from acting. Taunts are only for enemies.
const COUNTED: [Control; 4] = [
    Control::Stun,
    Control::Root,
    Control::Silence,
    Control::Shove,
];

/// How many times each control worked on a character in the last seconds. The
/// more often, the shorter it lasts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Resistance {
    counts: [u8; COUNTED.len()],
    /// Seconds before each count is forgotten.
    clocks: [f32; COUNTED.len()],
}

impl Resistance {
    /// Counts a control that would last some seconds. Returns the part of them
    /// for which it works, or `None` when the character is immune.
    pub(super) fn resist(&mut self, control: Control, seconds: f32) -> Option<f32> {
        let Some(place) = COUNTED.iter().position(|other| *other == control) else {
            return Some(1.0);
        };
        let share = *SHARES.get(usize::from(self.counts[place]))?;
        self.counts[place] += 1;
        // Seconds without this control, so they start when it ends.
        self.clocks[place] = self.clocks[place].max(seconds * share + CONTROL_MEMORY);
        Some(share)
    }

    /// Cleansing ends the control early, not the memory of it.
    pub(super) fn cleansed(&mut self, control: Control) {
        if let Some(place) = COUNTED.iter().position(|other| *other == control) {
            self.clocks[place] = self.clocks[place].min(CONTROL_MEMORY);
        }
    }

    pub(super) fn tick(&mut self, seconds: f32) {
        for (count, clock) in self.counts.iter_mut().zip(&mut self.clocks) {
            if *count > 0 {
                *clock -= seconds;
                if *clock <= 0.001 {
                    (*count, *clock) = (0, 0.0);
                }
            }
        }
    }

    pub(super) fn is_empty(&self) -> bool {
        self.counts.iter().all(|count| *count == 0)
    }

    /// What the character resists, for the player: the control, the part of its
    /// time for which it would work now (zero for immune) and the seconds left.
    pub fn iter(&self) -> impl Iterator<Item = (Control, f32, f32)> {
        (0..COUNTED.len())
            .filter(|place| self.counts[*place] > 0)
            .map(|place| {
                let share = SHARES.get(usize::from(self.counts[place])).copied();
                (COUNTED[place], share.unwrap_or(0.0), self.clocks[place])
            })
    }
}

/// What a character can do right now, whoever moves it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Freedom {
    pub walk: bool,
    pub cast: bool,
    /// Cast the spells that move who casts them.
    pub leap: bool,
    pub attack: bool,
}

impl Freedom {
    pub fn of(statuses: &Statuses, shove: Option<&Shove>) -> Self {
        let is_shoved = shove.is_some_and(Shove::is_forced);
        let is_blocked = statuses.is_stunned() || statuses.is_untouchable() || is_shoved;
        let is_moving_alone = shove.is_some();
        let cast = !is_blocked && !statuses.is_silenced();
        Self {
            walk: !is_blocked && !is_moving_alone && !statuses.is_rooted(),
            cast,
            leap: cast && !is_moving_alone && !statuses.is_rooted(),
            attack: !is_blocked && !is_moving_alone,
        }
    }

    /// Whether cast and channel go on, for the spells that can be interrupted.
    pub fn keeps_casting(&self) -> bool {
        self.cast
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_control_works_less_and_less() {
        let mut resistance = Resistance::default();
        for share in SHARES {
            assert_eq!(resistance.resist(Control::Stun, 1.0), Some(share));
        }
        assert_eq!(resistance.resist(Control::Stun, 1.0), None);
        // Each kind has its own count.
        assert_eq!(resistance.resist(Control::Root, 1.0), Some(1.0));
        // The memory starts when the longest stun ends, after one second. The
        // attempts that failed do not make the immunity longer.
        resistance.tick(CONTROL_MEMORY + 0.9);
        assert_eq!(resistance.resist(Control::Stun, 1.0), None);
        resistance.tick(0.1);
        assert_eq!(resistance.resist(Control::Stun, 1.0), Some(1.0));
    }

    #[test]
    fn slows_and_taunts_are_not_counted() {
        let mut resistance = Resistance::default();
        for _ in 0..10 {
            assert_eq!(resistance.resist(Control::Slow, 1.0), Some(1.0));
            assert_eq!(resistance.resist(Control::Taunt, 1.0), Some(1.0));
        }
        assert!(resistance.is_empty());
    }
}
