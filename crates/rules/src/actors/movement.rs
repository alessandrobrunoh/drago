//! Walking along a path, the same for every character.

use bevy::prelude::*;

use super::{Body, Facing, Faction, Position};
use crate::{
    combat::{
        cast::{self, Casting, Channeling, Standing},
        control::Freedom,
        damage::Dead,
        shove::Shove,
        stats::{Sheet, Stat},
        status::Statuses,
    },
    world::{
        grid::Map,
        iso::haste,
        pathfinding::{find_path, is_line_clear, walk_straight},
    },
};

/// Seconds to reach full speed: enough to feel some weight, too short to wait.
const START_TIME: f32 = 0.06;

/// Points still to walk through, the nearest last.
#[derive(Component, Clone, Debug, Default)]
pub struct Mover {
    path: Vec<Vec2>,
    /// Part of the full speed reached so far. A change of path keeps it.
    pace: f32,
}

impl Mover {
    /// Finds the way, however long it is. For who has nobody to choose it.
    pub fn go_to(&mut self, map: &Map, from: Vec2, to: Vec2) {
        self.path = find_path(map, from, to);
        self.path.reverse();
    }

    /// Walks towards a point and stops against walls and cliffs. For players,
    /// who choose the way on their own.
    pub fn head_to(&mut self, map: &Map, from: Vec2, to: Vec2) {
        self.path = walk_straight(map, from, to);
        self.path.reverse();
    }

    pub fn stop(&mut self) {
        self.path.clear();
        self.pace = 0.0;
    }

    pub fn is_moving(&self) -> bool {
        !self.path.is_empty()
    }

    /// Where the character will stop.
    pub fn destination(&self) -> Option<Vec2> {
        self.path.first().copied()
    }
}

type Walkers<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Position,
        &'static mut Facing,
        &'static mut Mover,
        &'static Sheet,
        &'static Statuses,
        Option<&'static Casting>,
        Option<&'static Channeling>,
        Option<&'static Standing>,
        Option<&'static Shove>,
    ),
    Without<Dead>,
>;

pub(super) fn walk(time: Res<Time>, mut walkers: Walkers) {
    let seconds = time.delta_secs();
    for (mut position, mut facing, mut mover, sheet, statuses, casting, channel, stand, shove) in
        &mut walkers
    {
        let pace = cast::pace(casting, channel, stand);
        if !mover.is_moving() || !Freedom::of(statuses, shove).walk || pace <= 0.0 {
            if mover.pace > 0.0 {
                mover.pace = 0.0;
            }
            continue;
        }
        mover.pace = (mover.pace + seconds / START_TIME).min(1.0);
        let mut left = Stat::Speed.now(sheet, statuses) * pace * mover.pace * seconds;
        while let Some(&target) = mover.path.last() {
            let offset = target - position.0;
            let distance = offset.length();
            let direction = offset.normalize_or_zero();
            if casting.is_none() && channel.is_none() && direction != Vec2::ZERO {
                facing.0 = direction;
            }
            let haste = haste(direction);
            if distance > left * haste {
                position.0 += direction * left * haste;
                break;
            }
            position.0 = target;
            left -= distance / haste;
            mover.path.pop();
        }
    }
}

/// Pushes overlapping enemies apart, so that a group does not look like one.
pub(crate) fn separate(
    time: Res<Time>,
    map: Res<Map>,
    mut characters: Query<(&mut Position, &Body, &Faction), Without<Dead>>,
) {
    const PUSH: f32 = 2.0;
    let mut pairs = characters.iter_combinations_mut();
    while let Some([(mut a, body_a, faction_a), (mut b, body_b, faction_b)]) = pairs.fetch_next() {
        if *faction_a != Faction::Enemies || *faction_b != Faction::Enemies {
            continue;
        }
        let offset = b.0 - a.0;
        let overlap = body_a.0 + body_b.0 - offset.length();
        if overlap <= 0.0 {
            continue;
        }
        let step = (PUSH * time.delta_secs()).min(overlap / 2.0);
        let push = offset.try_normalize().unwrap_or(Vec2::X) * step;
        for (position, push) in [(&mut a, -push), (&mut b, push)] {
            let target = position.0 + push;
            if is_line_clear(&map, position.0, target) {
                position.0 = target;
            }
        }
    }
}
