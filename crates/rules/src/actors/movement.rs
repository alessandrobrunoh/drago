//! Walking along a path, the same for every character.

use bevy::prelude::*;

use super::{Allegiance, Body, Facing, Faction, Position, Stance, side_of};
use crate::{
    battle::Team,
    combat::{
        cast::{self, ActiveSpell, Casting, Channeling, Standing},
        control::Freedom,
        damage::Dead,
        runic::RunicArea,
        shove::Shove,
        stats::{Sheet, Stat},
        status::Statuses,
    },
    items::inventory::{Inventory, burden, carry_limit},
    mounts::Riding,
    world::{
        grid::{Map, tile_of},
        iso::haste,
        pathfinding::{CLEARANCE, find_path, is_line_clear, walk_straight},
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

    /// Whether the way from a position passes over one of these tiles, for who
    /// was going there before something was built on them.
    pub(crate) fn crosses(&self, from: Vec2, tiles: &[IVec2]) -> bool {
        let mut at = from;
        self.path.iter().rev().any(|&next| {
            let steps = (at.distance(next) / 0.1).ceil().max(1.0) as i32;
            let is_crossing = (1..=steps).any(|step| {
                let point = at.lerp(next, step as f32 / steps as f32);
                let low = tile_of(point - CLEARANCE);
                let high = tile_of(point + CLEARANCE);
                tiles.iter().any(|tile| {
                    (low.x..=high.x).contains(&tile.x) && (low.y..=high.y).contains(&tile.y)
                })
            });
            at = next;
            is_crossing
        })
    }

    /// Where the character will stop.
    pub fn destination(&self) -> Option<Vec2> {
        self.path.first().copied()
    }

    /// The point the character is walking to now.
    pub fn next_point(&self) -> Option<Vec2> {
        self.path.last().copied()
    }

    /// Who cannot walk for a moment starts again from still.
    pub fn halt(&mut self) {
        self.pace = 0.0;
    }

    /// Walks along the path for a step, at a speed in tiles per second, until
    /// something denies the way. Returns where it looked while walking.
    ///
    /// The rules walk everybody with it, and the client its own character before
    /// the server answers.
    pub fn advance(
        &mut self,
        at: &mut Vec2,
        speed: f32,
        seconds: f32,
        is_denied: impl Fn(Vec2, Vec2) -> bool,
    ) -> Option<Vec2> {
        self.pace = (self.pace + seconds / START_TIME).min(1.0);
        let mut left = speed * self.pace * seconds;
        let mut looks = None;
        while let Some(&target) = self.path.last() {
            let offset = target - *at;
            let distance = offset.length();
            let direction = offset.normalize_or_zero();
            if direction != Vec2::ZERO {
                looks = Some(direction);
            }
            let haste = haste(direction);
            let next = *at + direction * distance.min(left * haste);
            if is_denied(*at, next) {
                break;
            }
            if distance > left * haste {
                *at = next;
                break;
            }
            *at = target;
            left -= distance / haste;
            self.path.pop();
        }
        looks
    }
}

/// Tiles per second of a character that walks freely, with effects and load.
pub fn walking_speed(
    sheet: &Sheet,
    statuses: &Statuses,
    inventory: Option<&Inventory>,
    riding: Option<&Riding>,
    is_in_arena: bool,
) -> f32 {
    // After every effect: a spell of speed helps, and does not undo it. In the
    // Arena nobody carries anything away.
    let load = inventory.filter(|_| !is_in_arena).map_or(1.0, |inventory| {
        let limit = carry_limit(riding.map(|riding| riding.animal));
        burden(inventory.carried_weight(), limit)
    });
    Stat::Speed.now(sheet, statuses) * load
}

type Walkers<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Body,
        &'static mut Position,
        &'static mut Facing,
        &'static mut Mover,
        &'static Sheet,
        &'static Statuses,
        Option<&'static Casting>,
        Option<&'static Channeling>,
        Option<&'static Standing>,
        Option<&'static Shove>,
        // What slows who carries too much. Only people have an inventory.
        (
            Option<&'static Inventory>,
            Option<&'static Riding>,
            Has<Team>,
        ),
    ),
    Without<Dead>,
>;

pub(super) fn walk(
    time: Res<Time>,
    mut walkers: Walkers,
    walls: Query<(&RunicArea, &ActiveSpell)>,
    stances: Query<Allegiance>,
) {
    let seconds = time.delta_secs();
    for (
        entity,
        body,
        mut position,
        mut facing,
        mut mover,
        sheet,
        statuses,
        casting,
        channel,
        stand,
        shove,
        (inventory, riding, is_in_arena),
    ) in &mut walkers
    {
        let pace = cast::pace(casting, channel, stand);
        if !mover.is_moving() || !Freedom::of(statuses, shove).walk || pace <= 0.0 {
            if mover.pace > 0.0 {
                mover.halt();
            }
            continue;
        }
        let speed = walking_speed(sheet, statuses, inventory, riding, is_in_arena) * pace;
        let mut at = position.0;
        let looks = mover.advance(&mut at, speed, seconds, |from, to| {
            is_denied(&walls, &stances, entity, from, to, body.0)
        });
        // Only what changed is marked, or it would be sent again.
        if at != position.0 {
            position.0 = at;
        }
        if let Some(direction) = looks.filter(|_| casting.is_none() && channel.is_none()) {
            facing.0 = direction;
        }
    }
}

/// Where a straight move that nobody walks ends, when a wall is on the way.
pub(crate) fn stopped_by_walls(
    walls: &Query<(&RunicArea, &ActiveSpell)>,
    stances: &Query<Allegiance>,
    walker: Entity,
    from: Vec2,
    to: Vec2,
    radius: f32,
) -> Vec2 {
    if !is_denied(walls, stances, walker, from, to, radius) {
        return to;
    }
    let steps = (from.distance(to) / 0.1).ceil().max(1.0) as usize;
    (1..=steps)
        .map(|step| from.lerp(to, step as f32 / steps as f32))
        .take_while(|&at| !is_denied(walls, stances, walker, from, at, radius))
        .last()
        .unwrap_or(from)
}

/// Whether a wall stops this step. Who is already inside one can walk out.
fn is_denied(
    walls: &Query<(&RunicArea, &ActiveSpell)>,
    stances: &Query<Allegiance>,
    walker: Entity,
    from: Vec2,
    to: Vec2,
    radius: f32,
) -> bool {
    walls.iter().any(|(wall, spell)| {
        let (Ok(owner), Ok(other)) = (stances.get(spell.caster), stances.get(walker)) else {
            return false;
        };
        let side = side_of(Stance::from(owner), Stance::from(other));
        wall.blocks_passage(side, from, to, radius)
            && !wall.blocks_passage(side, from, from, radius)
    })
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
