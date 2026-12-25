//! Towers belong to who stands around them, and wear the opponents down.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::{Battle, Phase, Score, Team};
use crate::{
    actors::Position,
    combat::damage::Dead,
    config::{CAPTURE_TIME, TOWER_DAMAGE_TIME, TOWER_RADIUS},
    mounts::Riding,
    net::Controller,
    world::island::ISLAND,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Tower {
    /// From -1, all red, to 1, all blue. Zero belongs to nobody.
    pub hold: f32,
    pub owner: Option<Team>,
    /// Both teams are in the circle: nothing moves.
    pub is_contested: bool,
}

impl Tower {
    /// Time passes with these people in the circle, blue first. Returns the
    /// team that captures the tower in this moment.
    pub fn pass(&mut self, crowd: [usize; 2], seconds: f32) -> Option<Team> {
        let [blue, red] = crowd;
        self.is_contested = blue > 0 && red > 0;
        if self.is_contested {
            return None;
        }
        // Without anybody it goes back to its owner.
        let present = [(blue, Team::Blue), (red, Team::Red)]
            .into_iter()
            .find(|(count, _)| *count > 0)
            .map(|(_, team)| team);
        let goal = present.or(self.owner).map_or(0.0, side);
        let step = speed(blue + red) * seconds / CAPTURE_TIME;
        self.hold = if (goal - self.hold).abs() <= step {
            goal
        } else {
            self.hold + step * (goal - self.hold).signum()
        };
        if self.owner.is_some_and(|team| self.hold * side(team) <= 0.0) {
            self.owner = None;
        }
        let taker = present.filter(|team| self.hold == side(*team) && self.owner != Some(*team));
        self.owner = taker.or(self.owner);
        taker
    }
}

fn side(team: Team) -> f32 {
    match team {
        Team::Blue => 1.0,
        Team::Red => -1.0,
    }
}

/// How much faster than one person alone.
fn speed(people: usize) -> f32 {
    match people {
        0 | 1 => 1.0,
        2 => 1.5,
        _ => 2.0,
    }
}

type Standing<'w, 's> = Query<
    'w,
    's,
    (
        &'static Team,
        &'static Position,
        &'static Controller,
        &'static mut Score,
    ),
    // From the saddle one can neither take a tower nor hold it.
    (Without<Dead>, Without<Riding>),
>;

pub(super) fn hold_towers(time: Res<Time>, mut battle: ResMut<Battle>, mut people: Standing) {
    if battle.phase != Phase::Fighting {
        return;
    }
    let seconds = time.delta_secs();
    for (tower, spot) in battle.towers.iter_mut().zip(ISLAND.towers) {
        // Who lost the connection does not count.
        let is_near = |position: &Position, controller: &Controller| {
            controller.0.is_some() && position.0.distance(spot) <= TOWER_RADIUS
        };
        let mut crowd = [0; 2];
        for (team, position, controller, _) in &people {
            crowd[*team as usize] += usize::from(is_near(position, controller));
        }
        if let Some(taker) = tower.pass(crowd, seconds) {
            for (team, position, controller, mut score) in &mut people {
                if *team == taker && is_near(position, controller) {
                    score.towers += 1;
                }
            }
        }
    }

    battle.since_damage += seconds;
    if battle.since_damage >= TOWER_DAMAGE_TIME {
        battle.since_damage -= TOWER_DAMAGE_TIME;
        let owners = battle.towers.map(|tower| tower.owner);
        for owner in owners.into_iter().flatten() {
            battle.lose(owner.other(), 1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEP: f32 = 1.0 / 60.0;

    /// Seconds until the tower belongs to someone.
    fn time_to_take(tower: &mut Tower, crowd: [usize; 2]) -> f32 {
        let steps = (1..60 * 60)
            .find(|_| tower.pass(crowd, STEP).is_some())
            .expect("captured");
        steps as f32 * STEP
    }

    #[test]
    fn more_people_are_faster() {
        for (people, seconds) in [(1, 10.0), (2, 10.0 / 1.5), (3, 5.0), (10, 5.0)] {
            let mut tower = Tower::default();
            let taken = time_to_take(&mut tower, [0, people]);
            assert!((taken - seconds).abs() < 0.1, "{people}: {taken}");
            assert_eq!(tower.owner, Some(Team::Red));
        }
    }

    #[test]
    fn a_tower_of_the_opponents_becomes_neutral_first() {
        let mut tower = Tower::default();
        time_to_take(&mut tower, [1, 0]);
        for _ in 0..(9.9 / STEP) as usize {
            tower.pass([0, 1], STEP);
        }
        assert_eq!(tower.owner, Some(Team::Blue));
        for _ in 0..(0.3 / STEP) as usize {
            tower.pass([0, 1], STEP);
        }
        assert_eq!(tower.owner, None);
        let left = time_to_take(&mut tower, [0, 1]);
        assert!((left - 9.8).abs() < 0.2, "{left}");
    }

    #[test]
    fn nothing_moves_while_both_teams_are_there() {
        let mut tower = Tower::default();
        tower.pass([1, 0], 5.0);
        let before = tower.hold;
        tower.pass([3, 1], 5.0);
        assert!(tower.is_contested);
        assert_eq!(tower.hold, before);
    }

    #[test]
    fn an_empty_circle_goes_back() {
        // An unfinished capture is lost.
        let mut tower = Tower::default();
        tower.pass([1, 0], 5.0);
        assert_eq!(tower.pass([0, 0], 5.0), None);
        assert_eq!((tower.hold, tower.owner), (0.0, None));
        // An owner recovers what the others had started to take.
        time_to_take(&mut tower, [1, 0]);
        tower.pass([0, 1], 5.0);
        assert_eq!(tower.pass([0, 0], 5.1), None);
        assert_eq!((tower.hold, tower.owner), (1.0, Some(Team::Blue)));
        // Returning to one's own tower is not a new capture.
        tower.pass([0, 1], 5.0);
        assert_eq!(tower.pass([1, 0], 9.0), None);
        assert_eq!(tower.owner, Some(Team::Blue));
    }
}
