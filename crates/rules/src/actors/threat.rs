//! Whom an enemy attacks: who hurts it most, or keeps its opponents alive.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::{Player, ai::Seen};
use crate::combat::{
    attack::AutoAttack,
    damage::Dead,
    definition::Side,
    fight::Blow,
    stats::{Sheet, Stat},
    status::Statuses,
};

/// Threat of each point of health given back. Taken away it is worth 1.
const HEALING_SHARE: f32 = 0.5;
/// How many times the threat of its target one must have to take its place.
/// Without it an enemy would run back and forth between two equal players.
const MARGIN: f32 = 1.2;

/// What an enemy remembers about each player of its fight. Only on the server,
/// and only for who chooses its target: small enemies and dragon.
#[derive(Component, Clone, Debug, Default, PartialEq)]
pub struct Threat(Vec<(Entity, f32)>);

impl Threat {
    /// Missing for who is not in this fight.
    pub fn of(&self, who: Entity) -> Option<f32> {
        let (_, amount) = self.0.iter().find(|(other, _)| *other == who)?;
        Some(*amount)
    }

    /// Everybody in this fight.
    pub(crate) fn listed(&self) -> impl Iterator<Item = Entity> {
        self.0.iter().map(|(who, _)| *who)
    }

    pub(super) fn forget(&mut self, who: Entity) {
        self.0.retain(|(other, _)| *other != who);
    }

    fn add(&mut self, who: Entity, amount: f32) {
        match self.0.iter_mut().find(|(other, _)| *other == who) {
            Some((_, total)) => *total += amount,
            None => self.0.push((who, amount)),
        }
    }

    /// Nobody has more than this player, who joins the fight if needed.
    pub(super) fn raise_to_top(&mut self, who: Entity) {
        let own = self.of(who).unwrap_or(0.0);
        let top = self.0.iter().map(|(_, amount)| *amount).fold(own, f32::max);
        self.add(who, top - own);
    }

    /// Who died, left the game or is protected starts again from nothing.
    pub(super) fn forget_missing(&mut self, players: &[Seen]) {
        self.0
            .retain(|(who, _)| players.iter().any(|seen| seen.entity == *who));
    }

    pub(super) fn clear(&mut self) {
        self.0.clear();
    }

    /// Among those who can be attacked, the one with the most threat. Whoever
    /// is the target already keeps that place within [`MARGIN`].
    pub(super) fn choose<'a>(
        &self,
        target: Option<Entity>,
        reachable: impl IntoIterator<Item = &'a Seen>,
    ) -> Option<Seen> {
        let mut top: Option<(Seen, f32)> = None;
        let mut held = None;
        for seen in reachable {
            let Some(amount) = self.of(seen.entity) else {
                continue;
            };
            if Some(seen.entity) == target {
                held = Some((*seen, amount));
            }
            if top.is_none_or(|(_, most)| amount > most) {
                top = Some((*seen, amount));
            }
        }
        let (first, most) = top?;
        match held {
            Some((seen, amount)) if most <= amount * MARGIN => Some(seen),
            _ => Some(first),
        }
    }
}

/// The player whom an enemy is attacking: everybody can see it.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Prey(#[entities] pub Option<Entity>);

/// Turns the blows of this step into threat. Only players make it: enemies who
/// heal each other do not count.
pub(crate) fn add_threat(
    mut blows: MessageReader<Blow>,
    players: Query<(&Sheet, &Statuses), With<Player>>,
    mut enemies: Query<&mut Threat, Without<Dead>>,
) {
    for blow in blows.read() {
        // Who left while a status was still working is no longer in the fight.
        let Ok((sheet, statuses)) = players.get(blow.author) else {
            continue;
        };
        let multiplier = Stat::Threat.now(sheet, statuses);
        match blow.side {
            Side::Hostile => {
                let amount = blow.lost * multiplier + blow.threat;
                if amount > 0.0
                    && let Ok(mut threat) = enemies.get_mut(blow.target)
                {
                    threat.add(blow.author, amount);
                }
            }
            Side::Allied => {
                let amount = blow.restored * multiplier * HEALING_SHARE;
                if amount <= 0.0 {
                    continue;
                }
                // A healer is noticed only by who fights already with one of
                // the two.
                for mut threat in &mut enemies {
                    if threat.of(blow.author).is_some() || threat.of(blow.target).is_some() {
                        threat.add(blow.author, amount);
                    }
                }
            }
        }
    }
}

/// Tells everybody whom each enemy is attacking.
pub(super) fn show_prey(mut enemies: Query<(&AutoAttack, &mut Prey, Has<Dead>)>) {
    for (attack, mut prey, is_dead) in &mut enemies {
        prey.set_if_neq(Prey(attack.target.filter(|_| !is_dead)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn people() -> [Seen; 3] {
        let mut world = World::new();
        [1.0, 2.0, 3.0].map(|x| Seen {
            entity: world.spawn_empty().id(),
            position: Vec2::X * x,
            radius: 0.3,
            health: 1.0,
        })
    }

    fn chosen(threat: &Threat, target: Option<Entity>, reachable: &[Seen]) -> Option<Entity> {
        Some(threat.choose(target, reachable)?.entity)
    }

    #[test]
    fn the_target_changes_only_beyond_the_margin() {
        let people = people();
        let [a, b, _] = people.map(|seen| seen.entity);
        let mut threat = Threat::default();
        threat.add(a, 100.0);
        threat.add(b, 119.0);
        assert_eq!(chosen(&threat, Some(a), &people), Some(a));
        // Without a target there is nobody to prefer.
        assert_eq!(chosen(&threat, None, &people), Some(b));
        threat.add(b, 2.0);
        assert_eq!(chosen(&threat, Some(a), &people), Some(b));
    }

    #[test]
    fn who_cannot_be_reached_is_skipped_but_not_forgotten() {
        let people = people();
        let [a, b, _] = people.map(|seen| seen.entity);
        let mut threat = Threat::default();
        threat.add(a, 500.0);
        threat.add(b, 10.0);
        assert_eq!(chosen(&threat, Some(a), &people[1..]), Some(b));
        assert_eq!(chosen(&threat, Some(b), &people), Some(a));
        assert_eq!(chosen(&threat, Some(a), &people[2..]), None);
    }

    #[test]
    fn who_is_gone_is_forgotten() {
        let people = people();
        let [a, b, _] = people.map(|seen| seen.entity);
        let mut threat = Threat::default();
        threat.add(a, 500.0);
        threat.add(b, 10.0);
        threat.forget_missing(&people[1..]);
        assert_eq!(threat.of(a), None);
        assert_eq!(threat.of(b), Some(10.0));
    }

    #[test]
    fn a_taunt_reaches_the_top_and_never_lowers() {
        let [a, b, c] = people().map(|seen| seen.entity);
        let mut threat = Threat::default();
        threat.raise_to_top(c);
        assert_eq!(threat.of(c), Some(0.0));
        threat.add(a, 500.0);
        threat.raise_to_top(b);
        assert_eq!(threat.of(b), Some(500.0));
        threat.add(b, 50.0);
        threat.raise_to_top(b);
        assert_eq!(threat.of(b), Some(550.0));
        assert_eq!(threat.of(a), Some(500.0));
    }
}
