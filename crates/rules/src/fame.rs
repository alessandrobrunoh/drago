//! What a person is worth for the enemies that they defeated. For now it only
//! grows.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    actors::{ActorKind, Player, Position, enemies::Called, threat::Threat},
    combat::{
        damage::{Dead, Died},
        status::Statuses,
    },
    config::FAME_RANGE,
    social::Party,
};

/// Nobody can lose it, spend it or give it away.
#[derive(
    Component, Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize,
)]
pub struct Fame(pub u64);

impl Fame {
    pub fn add(&mut self, amount: u64) {
        self.0 = self.0.saturating_add(amount);
    }
}

type Earner = (
    Entity,
    &'static Position,
    Option<&'static Party>,
    &'static Statuses,
    &'static mut Fame,
);

/// Shares what each fallen enemy is worth, in equal parts, among who fought it
/// and the parties of these. Who is dead or far away has no part, and takes
/// nothing from the others.
pub(crate) fn earn(
    mut deaths: MessageReader<Died>,
    // Or one could make a boss, or a command, call them again and again.
    fallen: Query<(&ActorKind, &Position, &Threat), Without<Called>>,
    mut people: Query<Earner, (With<Player>, Without<Dead>)>,
) {
    for death in deaths.read() {
        let Ok((kind, place, threat)) = fallen.get(death.0) else {
            continue;
        };
        let worth = kind.def().fame;
        if worth == 0 {
            continue;
        }
        let near: Vec<_> = people
            .iter()
            .filter(|(_, position, ..)| position.0.distance(place.0) <= FAME_RANGE)
            .map(|(who, _, party, ..)| (who, party.copied(), threat.of(who).is_some()))
            .collect();
        let parties: Vec<_> = near
            .iter()
            .filter(|(.., fought)| *fought)
            .filter_map(|(_, party, _)| *party)
            .collect();
        let earners: Vec<_> = near
            .iter()
            .filter(|(_, party, fought)| {
                *fought || party.is_some_and(|party| parties.contains(&party))
            })
            .map(|(who, ..)| *who)
            .collect();
        let part = share(worth, earners.len());
        for who in earners {
            if let Ok((.., statuses, mut fame)) = people.get_mut(who) {
                // The bonus of one takes nothing from the others.
                fame.add((part as f32 * statuses.fame_multiplier()) as u64);
            }
        }
    }
}

/// The part of each one. Nobody fights for nothing.
fn share(worth: u32, people: usize) -> u32 {
    (worth / people.max(1) as u32).max(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_parts_without_fractions() {
        assert_eq!(share(100, 1), 100);
        assert_eq!(share(100, 3), 33);
        assert_eq!(share(3, 5), 1);
    }

    #[test]
    fn the_most_fame_does_not_start_again_from_zero() {
        let mut fame = Fame(u64::MAX - 1);
        fame.add(100);
        assert_eq!(fame, Fame(u64::MAX));
    }
}
