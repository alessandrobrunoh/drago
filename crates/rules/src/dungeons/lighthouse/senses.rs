//! How the enemies of the lighthouse notice people, each kind in its own way.
//! The rest is up to `actors::enemies`, as for every small enemy.
//!
//! * the moths see who is in the light;
//! * the keepers are blind, and hear who walks and who fights;
//! * the snuffers only care for the flames, until somebody comes too close.

use bevy::prelude::*;
use drago_content::DungeonId;

use super::{
    Shade,
    braziers::{Beacon, switch},
    light::Glowing,
};
use crate::{
    actors::{
        ActorKind, Facing, Mover, Player, Position,
        enemies::{Minion, Noticed},
    },
    combat::{
        damage::{Dead, Shielded},
        fight::Fight,
        status::Statuses,
    },
    dungeons::{Belongs, Boss, Fixture},
    world::grid::{Map, tile_center, tile_of},
};

/// Distance at which every enemy feels somebody, even in the dark.
const TOUCH: f32 = 1.8;
/// Distance at which a keeper hears steps and blows.
const HEARING: f32 = 8.0;
/// Distance at which a snuffer minds people.
const PERSONAL: f32 = 3.0;
/// Nobody is noticed from farther than this, not even by who was hurt.
const FAR: f32 = 15.0;
/// Seconds for which an enemy goes on after who it does not notice any more.
const MEMORY: f32 = 2.5;

/// Distance from its place at which a snuffer goes to put out a brazier.
const ROUND: f32 = 14.0;
/// Distance from which it reaches the flame.
const ARM: f32 = 1.9;
/// Seconds it takes.
const SNUFF_TIME: f32 = 1.4;
/// A snuffer that is called back does not go after people farther than this.
const BUSY: f32 = 10.0;

/// The brazier that a snuffer is going to put out.
#[derive(Component, Debug)]
pub struct Errand {
    /// Where the snuffer waits when there is no flame to put out.
    post: Vec2,
    goal: Option<Entity>,
    /// Seconds spent in front of it.
    elapsed: f32,
}

type Newcomers<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static ActorKind,
        &'static Belongs,
        &'static Minion,
    ),
    (Without<Noticed>, Without<Boss>),
>;

pub(super) fn awaken(mut commands: Commands, enemies: Newcomers) {
    for (entity, kind, owner, minion) in &enemies {
        if owner.0.dungeon() != DungeonId::Lighthouse {
            continue;
        }
        let mut enemy = commands.entity(entity);
        enemy.insert(Noticed::default());
        if *kind == ActorKind::Snuffer {
            enemy.insert(Errand {
                post: minion.home,
                goal: None,
                elapsed: 0.0,
            });
        }
    }
}

type People<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Position,
        &'static Shade,
        &'static Mover,
        Has<Glowing>,
    ),
    (With<Player>, Without<Dead>, Without<Shielded>),
>;

pub(super) fn sense(
    time: Res<Time>,
    map: Res<Map>,
    people: People,
    mut enemies: Query<(&ActorKind, &Position, &Fight, &mut Noticed), Without<Dead>>,
) {
    for (kind, position, fight, mut noticed) in &mut enemies {
        noticed.0.retain(|_, left| {
            *left -= time.delta_secs();
            *left > 0.0
        });
        for (person, at, shade, mover, is_glowing) in &people {
            let gap = position.0.distance(at.0);
            if gap > FAR {
                continue;
            }
            let has_hurt = is_glowing && fight.foe == Some(person);
            let is_noticed = has_hurt
                || gap <= TOUCH
                || match kind {
                    ActorKind::Keeper => gap <= HEARING && (is_glowing || mover.is_moving()),
                    ActorKind::Snuffer => gap <= PERSONAL,
                    _ => shade.is_lit,
                };
            if is_noticed && !map.has_barrier(position.0, at.0) {
                noticed.0.insert(person, MEMORY);
            }
        }
    }
}

type Snuffers<'w, 's> = Query<
    'w,
    's,
    (
        &'static Position,
        &'static mut Facing,
        &'static mut Minion,
        &'static Noticed,
        &'static Statuses,
        &'static mut Errand,
    ),
    Without<Dead>,
>;

/// A snuffer moves its home next to the flame, and goes there on its own.
pub(super) fn run_errands(
    mut commands: Commands,
    time: Res<Time>,
    map: Res<Map>,
    mut snuffers: Snuffers,
    mut braziers: Query<(Entity, &Position, &mut Fixture), Without<Beacon>>,
) {
    for (position, mut facing, mut minion, noticed, statuses, mut errand) in &mut snuffers {
        if !noticed.0.is_empty() || statuses.is_stunned() {
            errand.elapsed = 0.0;
            // On the way to a flame it can still be disturbed.
            if minion.is_returning && position.0.distance(minion.home) <= BUSY {
                minion.is_returning = false;
            }
            continue;
        }
        let goal = braziers
            .iter()
            .filter(|(_, at, fixture)| {
                **fixture == Fixture::Brazier { is_lit: true }
                    && at.0.distance(errand.post) <= ROUND
                    && !map.has_barrier(errand.post, at.0)
            })
            .map(|(brazier, at, _)| (brazier, at.0))
            .min_by(|(_, a), (_, b)| {
                let gap = |at: &Vec2| at.distance_squared(position.0);
                gap(a).total_cmp(&gap(b))
            });
        let Some((brazier, at)) = goal else {
            if errand.goal.take().is_some() {
                minion.home = errand.post;
                minion.is_returning = false;
            }
            continue;
        };
        if errand.goal != Some(brazier) {
            errand.goal = Some(brazier);
            errand.elapsed = 0.0;
            minion.home = beside(&map, at, position.0);
            // It was going somewhere else: it has to look for the way again.
            minion.is_returning = false;
        }
        if position.0.distance(at) > ARM {
            errand.elapsed = 0.0;
            continue;
        }
        facing.0 = (at - position.0).normalize_or(facing.0);
        errand.elapsed += time.delta_secs();
        if errand.elapsed >= SNUFF_TIME
            && let Ok((_, _, mut fixture)) = braziers.get_mut(brazier)
        {
            switch(&mut commands, brazier, &mut fixture, false);
        }
    }
}

/// The free tile next to a brazier that is the nearest to who goes there.
fn beside(map: &Map, brazier: Vec2, from: Vec2) -> Vec2 {
    let tile = tile_of(brazier);
    (-1..=1)
        .flat_map(|y| (-1..=1).map(move |x| tile + IVec2::new(x, y)))
        .filter(|near| map.is_walkable(*near))
        .map(tile_center)
        .filter(|near| !map.has_barrier(*near, brazier))
        .min_by(|a, b| {
            let gap = |place: &Vec2| place.distance_squared(from);
            gap(a).total_cmp(&gap(b))
        })
        .unwrap_or(brazier)
}
