//! Small enemies: camps, chase, choice of the spell and return.

use bevy::{platform::collections::HashMap, prelude::*};

use super::{
    Actor, ActorKind, Mover, Player, Position,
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
        spells::SpellId,
        status::Statuses,
    },
    config::CAMP_RESPAWN,
    dungeons::{Belongs, Boss, Storey, floors::busy_floors},
    gold::Ledger,
    items::{drops::sack_of, sack::Fallen},
    mounts::Riding,
    state::AppState,
    world::{
        chunks::{ActiveChunks, ChunkChanged},
        grid::{Map, chunk_of, tile_center, tile_of},
        pathfinding::is_line_clear,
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
/// Seconds between two steps away from a foe.
const STEP_BACK: f32 = 2.2;
/// Pause after each spell.
const PAUSE: f32 = 0.6;
/// Seconds the body stays on the ground.
const BODY_TIME: f32 = 0.9;

/// Thinks as a small enemy: chases who comes near its place, and goes back.
#[derive(Component, Debug)]
#[require(Threat, Prey)]
pub struct Minion {
    /// Its camp in the open world. Missing in the dungeons, where enemies stay
    /// as long as the dungeon.
    pub camp: Option<usize>,
    pub home: Vec2,
    pub is_returning: bool,
    repath: f32,
    pause: f32,
    /// Riders that it forgot: it does not notice them again until they go out
    /// of its sight, get off or hurt it.
    ignored: Vec<Entity>,
}

impl Minion {
    pub fn new(camp: Option<usize>, home: Vec2) -> Self {
        Self {
            camp,
            home,
            is_returning: false,
            repath: 0.0,
            pause: 0.0,
            ignored: Vec::new(),
        }
    }
}

/// How an enemy fights when it is not like the others of its kind. The module of
/// its dungeon decides, and [`think`] follows.
#[derive(Component, Clone, Debug, Default, PartialEq)]
pub struct Tactics {
    /// Instead of the spells of its kind.
    pub spells: Option<Vec<SpellId>>,
    /// It steps back from who comes closer than this.
    pub distance: f32,
    /// The companion it protects: it goes for who is nearest to there, whatever
    /// the others do. Only a taunt takes it away.
    pub ward: Option<Vec2>,
    /// A companion is fighting: it sees as far as if it was hurt.
    pub is_alarmed: bool,
    /// It has something else to do, and does not fight.
    pub is_busy: bool,
}

/// Called by a boss during its fight, or by a person with a command. It leaves
/// nothing behind.
#[derive(Component, Clone, Copy, Debug)]
pub struct Called;

/// Seconds left to an enemy that goes away on its own.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Fleeting(pub f32);

/// Senses of its own, instead of the eyes of the others: an enemy that has them
/// knows only these players, each one for some more seconds. Its dungeon writes
/// them.
#[derive(Component, Clone, Debug, Default)]
pub struct Noticed(pub HashMap<Entity, f32>);

/// Time since death, to remove the body after its animation.
#[derive(Component, Debug, Default)]
pub struct Corpse(f32);

impl Corpse {
    /// For who takes longer than the others to fall.
    pub fn lasting(seconds: f32) -> Self {
        Self(BODY_TIME - seconds)
    }
}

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
                let members = minions
                    .iter()
                    .filter(|(_, minion)| minion.camp == Some(index));
                for (entity, _) in members {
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
                    Minion::new(Some(index), home),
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
        (
            &'static Arms,
            &'static mut AutoAttack,
            &'static mut Threat,
            Option<&'static Noticed>,
        ),
        Option<&'static Shove>,
        (Has<Casting>, Has<Channeling>, Option<&'static Tactics>),
    ),
    (Without<Dead>, Without<Player>, Without<Shielded>),
>;

/// A free place away from a foe that is too close, straight back or a little to
/// the side.
fn step_back(map: &Map, from: Vec2, foe: Vec2, home: Vec2) -> Option<Vec2> {
    const STEP: f32 = 2.5;
    let away = (from - foe).try_normalize().unwrap_or(Vec2::X);
    [0.0, 0.6, -0.6, 1.2, -1.2]
        .into_iter()
        .map(|turn: f32| from + Vec2::from_angle(turn).rotate(away) * STEP)
        .find(|spot| {
            spot.distance(home) < LEASH * 0.7
                && map.is_walkable(tile_of(*spot))
                && is_line_clear(map, from, *spot)
        })
}

type Forgetful<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Minion,
        &'static mut Threat,
        &'static mut AutoAttack,
        &'static mut Mover,
    ),
    (Without<Dead>, Without<Boss>),
>;

/// Who gets on an animal is forgotten by the small enemies that had them in
/// mind. With nobody else to fight, [`think`] sends them home.
pub(super) fn forget_riders(riders: Query<Entity, Added<Riding>>, mut minions: Forgetful) {
    for rider in &riders {
        for (mut minion, mut threat, mut auto, mut mover) in &mut minions {
            let is_chasing = auto.target == Some(rider);
            if !is_chasing && threat.of(rider).is_none() {
                continue;
            }
            threat.forget(rider);
            if is_chasing {
                auto.target = None;
                mover.stop();
            }
            if !minion.ignored.contains(&rider) {
                minion.ignored.push(rider);
            }
        }
    }
}

pub(super) fn think(
    time: Res<Time>,
    map: Res<Map>,
    players: LivingPlayers,
    riders: Query<(), With<Riding>>,
    mut minions: Thinking,
    mut requests: MessageWriter<CastRequest>,
) {
    let players = see_players(&players);
    // The dungeons are full of enemies that nobody can meet yet.
    let busy = busy_floors(players.iter().map(|player| player.position));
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
        (arms, mut auto, mut threat, noticed),
        shove,
        (casting, channeling, tactics),
    ) in &mut minions
    {
        let is_resting = auto.target.is_none()
            && !minion.is_returning
            && health.current >= health.max
            && position.0.distance(minion.home) < 0.5
            && statuses.iter().next().is_none();
        if is_resting && Storey::at(minion.home).is_some_and(|floor| !busy.contains(&floor)) {
            continue;
        }
        minion.repath -= time.delta_secs();
        minion.pause -= time.delta_secs();
        threat.forget_missing(&players);
        if !minion.ignored.is_empty() {
            let home = minion.home;
            minion.ignored.retain(|&who| {
                threat.of(who).is_none()
                    && riders.contains(who)
                    && players.iter().any(|p| {
                        p.entity == who
                            && (position.0.distance(p.position) < SIGHT
                                || home.distance(p.position) < SIGHT)
                    })
            });
        }
        let taunter = statuses
            .taunted_by()
            .and_then(|who| players.iter().find(|p| p.entity == who).copied());
        if let Some(taunter) = taunter {
            // It stays its target when the taunt ends, until somebody does more.
            threat.raise_to_top(taunter.entity);
        }
        let is_busy = tactics.is_some_and(|tactics| tactics.is_busy);
        if casting || channeling || is_busy || statuses.is_stunned() {
            continue;
        }
        let from_home = position.0.distance(minion.home);
        let is_alarmed = tactics.is_some_and(|tactics| tactics.is_alarmed);
        let sight = if is_alarmed || health.current < health.max {
            LEASH
        } else {
            SIGHT
        };
        let ward = tactics.and_then(|tactics| tactics.ward);
        let known = players
            .iter()
            .filter(|p| noticed.is_none_or(|known| known.0.contains_key(&p.entity)))
            .filter(|p| !minion.ignored.contains(&p.entity));
        let foe = taunter
            .or_else(|| {
                let near_home = known
                    .clone()
                    .filter(|p| minion.home.distance(p.position) <= LEASH);
                threat
                    .choose(auto.target, near_home)
                    .filter(|_| ward.is_none())
            })
            .or_else(|| {
                nearest(ward.unwrap_or(position.0), known)
                    .filter(|p| position.0.distance(p.position) < sight)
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
        let spells = tactics
            .and_then(|tactics| tactics.spells.as_deref())
            .unwrap_or(kind.def().spells);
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
        if tactics.is_some_and(|tactics| gap < tactics.distance) {
            if minion.repath > 0.0 {
                if mover.is_moving() {
                    continue;
                }
                // Between two steps back it stands and strikes.
            } else if let Some(spot) = step_back(&map, position.0, foe.position, minion.home) {
                minion.repath = STEP_BACK;
                mover.go_to(&map, position.0, spot);
                continue;
            }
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

/// Those of the dungeons are counted by their own modules.
pub(super) fn fade(
    mut commands: Commands,
    time: Res<Time>,
    mut fleeting: Query<(Entity, &mut Fleeting), (Without<Dead>, Without<Belongs>)>,
) {
    for (entity, mut fleeting) in &mut fleeting {
        fleeting.0 -= time.delta_secs();
        if fleeting.0 <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

pub(super) fn remove_dead(
    mut commands: Commands,
    time: Res<Time>,
    mut deaths: MessageReader<Died>,
    // Those of the dungeons are in `dungeons/copies.rs`.
    fallen: Query<(&ActorKind, &Position, &Minion, Has<Called>), Without<Boss>>,
    mut bodies: Query<(Entity, &mut Corpse)>,
    mut camps: ResMut<CampStates>,
    mut rng: ResMut<Rng>,
    mut ledger: ResMut<Ledger>,
    mut sacks: MessageWriter<Fallen>,
) {
    for death in deaths.read() {
        let Ok((kind, position, minion, is_called)) = fallen.get(death.0) else {
            continue;
        };
        commands.entity(death.0).insert(Corpse::default());
        if let Some(camp) = minion.camp
            && let Some(alive) = camps.alive.get_mut(&camp)
        {
            *alive = alive.saturating_sub(1);
            if *alive == 0 {
                let end = time.elapsed_secs_f64() + f64::from(CAMP_RESPAWN);
                camps.empty_until.insert(camp, end);
            }
        }
        // Or one could make a boss call them again and again.
        if !is_called {
            sacks.write(sack_of(*kind, position.0, &mut rng, &mut ledger));
        }
    }
    for (entity, mut corpse) in &mut bodies {
        corpse.0 += time.delta_secs();
        if corpse.0 > BODY_TIME {
            commands.entity(entity).despawn();
        }
    }
}
