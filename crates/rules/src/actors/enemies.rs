//! Small enemies: camps, chase, choice of the spell and return.

use bevy::{platform::collections::HashMap, prelude::*};
use bevy_replicon::prelude::Replicated;

use super::{
    Actor, ActorKind, Faction, Mover, Player, Position,
    ai::{LivingPlayers, Readiness, Seen, choose_spell, nearest, see_players},
    threat::{Prey, Threat},
};
use crate::{
    combat::{
        attack::{Arms, AutoAttack},
        cast::{CastRequest, Casting, Channeling, Cooldowns},
        damage::{Dead, Died, Health, Shielded},
        mana::Mana,
        shove::Shove,
        status::Statuses,
    },
    config::CAMP_RESPAWN,
    items::{
        drops::{GroundItem, loot},
        inventory::Item,
    },
    state::AppState,
    world::{
        chunks::{ActiveChunks, ChunkChanged},
        grid::{Map, chunk_of, tile_center, tile_of},
        random::Rng,
    },
};

/// Distance at which an enemy notices a player.
const SIGHT: f32 = 7.5;
/// Distance from home at which an enemy gives up, and at which it leaves alone
/// who made it angry.
const LEASH: f32 = 15.0;
/// Seconds between two changes of path.
const REPATH: f32 = 0.35;
/// Pause after each spell.
const PAUSE: f32 = 0.6;
/// Seconds the body stays on the ground.
const BODY_TIME: f32 = 0.9;

/// Member of a camp.
#[derive(Component, Debug)]
pub struct Minion {
    pub camp: usize,
    pub home: Vec2,
    pub is_returning: bool,
    repath: f32,
    pause: f32,
}

/// Time since death, to remove the body after its animation.
#[derive(Component, Debug, Default)]
pub struct Corpse(f32);

/// Enemies still alive in the active camps, and camps left empty.
#[derive(Resource, Debug, Default)]
pub struct CampStates {
    alive: HashMap<usize, usize>,
    /// Game time at which a defeated camp fills up again.
    empty_until: HashMap<usize, f64>,
}

pub(super) fn forget_camps(mut camps: ResMut<CampStates>, mut active: ResMut<ActiveChunks>) {
    *camps = CampStates::default();
    *active = ActiveChunks::default();
}

pub(super) fn update_camps(
    mut commands: Commands,
    time: Res<Time>,
    map: Res<Map>,
    mut changes: MessageReader<ChunkChanged>,
    active: Res<ActiveChunks>,
    mut camps: ResMut<CampStates>,
    minions: Query<(Entity, &Minion)>,
) {
    let now = time.elapsed_secs_f64();
    for change in changes.read() {
        let here = map
            .camps
            .iter()
            .enumerate()
            .filter(|(_, camp)| chunk_of(camp.position) == change.chunk);
        for (index, camp) in here {
            if !change.active {
                camps.alive.remove(&index);
                for (entity, _) in minions.iter().filter(|(_, minion)| minion.camp == index) {
                    commands.entity(entity).despawn();
                }
                continue;
            }
            let is_empty = camps.empty_until.get(&index).is_some_and(|end| *end > now);
            // A chunk can change twice between two readings.
            if is_empty || !active.contains(camp.position) || camps.alive.contains_key(&index) {
                continue;
            }
            camps.empty_until.remove(&index);
            camps.alive.insert(index, camp.members.len());
            for (slot, &kind) in camp.members.iter().enumerate() {
                let home = home(&map, camp.position, slot);
                commands.spawn((
                    Actor::new(kind, home),
                    Minion {
                        camp: index,
                        home,
                        is_returning: false,
                        repath: 0.0,
                        pause: 0.0,
                    },
                    Threat::default(),
                    Prey::default(),
                    DespawnOnExit(AppState::Playing),
                ));
            }
        }
    }
}

/// Members stand in a circle around the camp, on free tiles of the same floor.
fn home(map: &Map, camp: Vec2, slot: usize) -> Vec2 {
    let spot = tile_center(tile_of(camp + Vec2::from_angle(slot as f32 * 2.1) * 1.4));
    if slot > 0 && map.is_walkable(tile_of(spot)) && !map.has_barrier(camp, spot) {
        spot
    } else {
        camp
    }
}

type Thinking<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static ActorKind,
        &'static Position,
        &'static mut Mover,
        &'static mut Health,
        &'static mut Minion,
        &'static Cooldowns,
        &'static mut Statuses,
        &'static mut Mana,
        (&'static Arms, &'static mut AutoAttack, &'static mut Threat),
        Option<&'static Shove>,
        (Has<Casting>, Has<Channeling>),
    ),
    (Without<Dead>, Without<Player>, Without<Shielded>),
>;

pub(super) fn think(
    time: Res<Time>,
    map: Res<Map>,
    players: LivingPlayers,
    mut minions: Thinking,
    mut requests: MessageWriter<CastRequest>,
) {
    let players = see_players(&players);
    let allies: Vec<Seen> = minions
        .iter()
        .map(|(entity, kind, position, _, health, ..)| {
            Seen::new(entity, position, kind.def().radius, health)
        })
        .collect();

    for (
        entity,
        kind,
        position,
        mut mover,
        mut health,
        mut minion,
        cooldowns,
        mut statuses,
        mut mana,
        (arms, mut auto, mut threat),
        shove,
        (casting, channeling),
    ) in &mut minions
    {
        minion.repath -= time.delta_secs();
        minion.pause -= time.delta_secs();
        threat.forget_missing(&players);
        let taunter = statuses
            .taunted_by()
            .and_then(|who| players.iter().find(|p| p.entity == who).copied());
        if let Some(taunter) = taunter {
            // It stays its target when the taunt ends, until somebody does more.
            threat.raise_to_top(taunter.entity);
        }
        if casting || channeling || statuses.is_stunned() {
            continue;
        }
        let from_home = position.0.distance(minion.home);
        let sight = if health.current < health.max {
            LEASH
        } else {
            SIGHT
        };
        let foe = taunter
            .or_else(|| {
                let near_home = players
                    .iter()
                    .filter(|p| minion.home.distance(p.position) <= LEASH);
                threat.choose(auto.target, near_home)
            })
            .or_else(|| {
                nearest(position.0, &players).filter(|p| position.0.distance(p.position) < sight)
            })
            // Enemies do not enter the city, not even after someone who is out.
            .filter(|_| !minion.is_returning && from_home <= LEASH && !map.is_safe(position.0));
        let Some(foe) = foe else {
            auto.target = None;
            threat.clear();
            if !minion.is_returning && from_home >= 0.5 {
                minion.is_returning = true;
                mover.go_to(&map, position.0, minion.home);
            }
            let full = Health::full(health.max);
            health.set_if_neq(full);
            if from_home < 0.5 {
                let full = Mana::full(mana.max);
                mana.set_if_neq(full);
                if minion.is_returning || statuses.iter().next().is_some() {
                    statuses.clear();
                }
                minion.is_returning = false;
                mover.stop();
            } else if !mover.is_moving() {
                mover.go_to(&map, position.0, minion.home);
            }
            continue;
        };
        auto.target = Some(foe.entity);
        let gap = position.0.distance(foe.position);
        let spells = kind.def().spells;
        let ready = Readiness {
            cooldowns,
            mana: &mana,
            statuses: &statuses,
            shove,
        };
        if minion.pause <= 0.0
            && let Some((spell, aim)) = choose_spell(&map, spells, position.0, ready, foe, &allies)
        {
            mover.stop();
            requests.write(CastRequest {
                caster: entity,
                spell,
                aim,
            });
            minion.pause = spell.def().cast_time + spell.def().channel + PAUSE;
            continue;
        }
        let wanted = arms.0.map_or(1.5, |attack| attack.range);
        // At the foot of a cliff it looks for the stairs instead of waiting.
        let is_walled = arms.0.is_none_or(|attack| attack.is_close())
            && map.has_barrier(position.0, foe.position);
        if gap <= wanted + foe.radius && !is_walled {
            mover.stop();
        } else if minion.repath <= 0.0 {
            minion.repath = REPATH;
            mover.go_to(&map, position.0, foe.position);
        }
    }
}

pub(super) fn remove_dead(
    mut commands: Commands,
    time: Res<Time>,
    mut deaths: MessageReader<Died>,
    fallen: Query<(&Position, &Minion, &Faction)>,
    mut bodies: Query<(Entity, &mut Corpse)>,
    mut camps: ResMut<CampStates>,
    mut rng: ResMut<Rng>,
) {
    for death in deaths.read() {
        let Ok((position, minion, _)) = fallen.get(death.0) else {
            continue;
        };
        commands.entity(death.0).insert(Corpse::default());
        if let Some(alive) = camps.alive.get_mut(&minion.camp) {
            *alive = alive.saturating_sub(1);
            if *alive == 0 {
                let end = time.elapsed_secs_f64() + f64::from(CAMP_RESPAWN);
                camps.empty_until.insert(minion.camp, end);
            }
        }
        for id in loot(&mut rng).into_iter().flatten() {
            commands.spawn((
                GroundItem(Item::new(id)),
                Position(position.0),
                Replicated,
                DespawnOnExit(AppState::Playing),
            ));
        }
    }
    for (entity, mut corpse) in &mut bodies {
        corpse.0 += time.delta_secs();
        if corpse.0 > BODY_TIME {
            commands.entity(entity).despawn();
        }
    }
}
