//! The great moth. It flies to the last brazier that was lit in its room, and
//! strikes who stands in the light. Who is in the dark does not exist for it: but
//! who strikes shines for a moment, and is seen like anybody else.
//!
//! Without a light it wanders and slowly heals, so the fight needs somebody to
//! light the braziers and somebody to stay away from them. Every now and then it
//! puts them out by itself.

use bevy::prelude::*;

use super::{
    Shade,
    braziers::{Flame, switch},
};
use crate::{
    actors::{
        Actor, ActorKind, Mover, Player, Position,
        ai::{LivingPlayers, Readiness, Seen, choose_spell, nearest, see_players},
        enemies::{Called, Minion},
    },
    combat::{
        attack::AutoAttack,
        cast::{Aim, CastRequest, Casting, Channeling, CombatEvent, Cooldowns},
        damage::{Dead, Health, Shielded},
        mana::Mana,
        spells::SpellId,
        status::Statuses,
    },
    dungeons::{Belongs, Boss, Fixture, Slot},
    state::AppState,
    world::{
        grid::{Map, tile_center, tile_of},
        random::Rng,
    },
};

/// Seconds between two spells, above and below half of its health.
const PAUSES: [f32; 2] = [1.6, 1.0];
/// Seconds between two times that it puts out a flame, in the same way.
const SNUFFING: [f32; 2] = [22.0, 13.0];
/// Shares of health at which it calls the small moths, and how many.
const CALLS: [(f32, usize); 2] = [(0.5, 3), (0.25, 4)];

/// Distance from its flame, or from itself, at which it minds people.
const JEALOUSY: f32 = 8.0;
/// It does not chase farther than this from its flame.
const TETHER: f32 = 6.5;
/// Distance at which it is close enough to who it strikes.
const CLOSE: f32 = 2.6;
/// It puts out the flames around it from this distance: well inside the area.
const OVER_THE_FLAME: f32 = 3.0;
/// Distance at which it flies around a flame.
const ORBIT: f32 = 2.2;
/// How far from the middle of the room it wanders in the dark.
const WANDER: f32 = 8.0;

const REPATH: f32 = 0.4;
/// Seconds between two points around a flame, and between two in the dark.
const HOPS: [f32; 2] = [1.1, 2.8];
/// Share of its health that comes back each second in the dark.
const HEALING: f32 = 0.004;

/// What the great moth has in mind.
#[derive(Component, Debug, Default)]
pub struct Longing {
    /// It has been fighting since the last time it was at rest.
    is_awake: bool,
    /// Seconds before the next spell.
    pause: f32,
    /// Seconds before it looks for its way again.
    repath: f32,
    /// Seconds before it puts out a flame.
    snuff: f32,
    /// Seconds spent in the dark since the last time it healed.
    dark: f32,
    /// It is on its way to nowhere, and any flame is better.
    is_wandering: bool,
    /// Angle from which it looks at its flame.
    angle: f32,
    /// Times it has already called the others.
    calls: usize,
}

type Asleep<'w, 's> = Query<'w, 's, (Entity, &'static ActorKind), (With<Boss>, With<Minion>)>;

/// It does not think as the other enemies.
pub(super) fn awaken(mut commands: Commands, bosses: Asleep) {
    for (entity, kind) in &bosses {
        if *kind == ActorKind::GreatMoth {
            commands
                .entity(entity)
                .remove::<Minion>()
                .insert(Longing::default());
        }
    }
}

type Moth<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Boss,
        &'static Position,
        &'static mut Mover,
        &'static mut Health,
        &'static mut AutoAttack,
        &'static mut Longing,
        &'static Cooldowns,
        &'static Mana,
        &'static Statuses,
        (Has<Casting>, Has<Channeling>),
        Has<Shielded>,
    ),
    (Without<Dead>, Without<Player>),
>;

type Braziers<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Position,
        &'static Belongs,
        &'static mut Fixture,
        Option<&'static Flame>,
    ),
>;

pub(super) fn think(
    mut commands: Commands,
    time: Res<Time>,
    map: Res<Map>,
    mut rng: ResMut<Rng>,
    players: LivingPlayers,
    shades: Query<&Shade>,
    mut braziers: Braziers,
    called: Query<(Entity, &Belongs), With<Called>>,
    mut moths: Moth,
    mut requests: MessageWriter<CastRequest>,
) {
    let seconds = time.delta_secs();
    for (
        entity,
        boss,
        position,
        mut mover,
        mut health,
        mut auto,
        mut longing,
        cooldowns,
        mana,
        statuses,
        (is_casting, is_channeling),
        is_shielded,
    ) in &mut moths
    {
        if is_shielded {
            // Everybody left, or died: it starts over, in the dark.
            if longing.is_awake {
                *longing = Longing::default();
                light_room(&mut commands, &mut braziers, boss, false);
                dismiss(&mut commands, &called, boss.slot);
            }
            continue;
        }
        let is_wild = usize::from(health.fraction() <= 0.5);
        if !longing.is_awake {
            longing.is_awake = true;
            longing.pause = PAUSES[0];
            longing.snuff = SNUFFING[0];
        }
        longing.pause -= seconds;
        longing.repath -= seconds;
        longing.snuff -= seconds;
        // Below half it does not wait for the time it had set before.
        longing.snuff = longing.snuff.min(SNUFFING[is_wild]);
        if let Some(&(share, count)) = CALLS.get(longing.calls)
            && health.fraction() <= share
        {
            longing.calls += 1;
            call(&mut commands, &map, &mut rng, boss.slot, position.0, count);
        }

        let goal = braziers
            .iter()
            .filter(|(_, at, owner, ..)| owner.0 == boss.slot && is_in_room(boss, at.0))
            .filter_map(|(_, at, _, _, flame)| Some((at.0, flame?.0)))
            .min_by(|(_, a), (_, b)| a.total_cmp(b))
            .map(|(at, _)| at);
        if goal.is_some() {
            longing.dark = 0.0;
        } else {
            longing.dark += seconds;
            if longing.dark >= 1.0 {
                longing.dark -= 1.0;
                if health.current < health.max {
                    let amount = health.max * HEALING;
                    health.heal(amount);
                }
            }
        }

        let people: Vec<Seen> = see_players(&players)
            .into_iter()
            .filter(|foe| {
                let is_near = foe.position.distance(position.0) <= JEALOUSY
                    || goal.is_some_and(|flame| foe.position.distance(flame) <= JEALOUSY);
                is_near
                    && is_in_room(boss, foe.position)
                    && shades.get(foe.entity).is_ok_and(|shade| shade.is_lit)
            })
            .collect();
        let foe = nearest(position.0, &people);
        auto.target = foe.map(|foe| foe.entity);
        if is_casting || is_channeling || statuses.is_stunned() {
            continue;
        }

        // The flame that it loves too much. The long cast is the warning.
        if let Some(flame) = goal.filter(|_| longing.snuff <= 0.0) {
            if position.0.distance(flame) > OVER_THE_FLAME {
                if longing.repath <= 0.0 {
                    longing.repath = REPATH;
                    mover.go_to(&map, position.0, flame);
                }
                continue;
            }
            if cooldowns.is_ready(SpellId::SnuffingWings) {
                let aim = Aim {
                    point: flame,
                    second_point: None,
                    unit: None,
                };
                cast(
                    &mut requests,
                    &mut mover,
                    entity,
                    SpellId::SnuffingWings,
                    aim,
                );
                longing.snuff = SNUFFING[is_wild];
                longing.pause = SpellId::SnuffingWings.def().cast_time + PAUSES[is_wild];
                longing.repath = longing.pause;
                continue;
            }
        }

        if let Some(foe) = foe {
            let ready = Readiness {
                cooldowns,
                mana,
                statuses,
                shove: None,
            };
            let spells = spells(position.0.distance(foe.position));
            if longing.pause <= 0.0
                && let Some((spell, aim)) = choose_spell(&map, &spells, position.0, ready, foe, &[])
            {
                cast(&mut requests, &mut mover, entity, spell, aim);
                // It stays there until the last step, then takes a breath.
                let time = spell.def().cast_time + spell.def().duration();
                longing.pause = time + PAUSES[is_wild];
                longing.repath = time;
                longing.is_wandering = false;
                continue;
            }
        }
        if goal.is_some() && longing.is_wandering {
            longing.is_wandering = false;
            longing.repath = 0.0;
        }
        if longing.repath > 0.0 {
            continue;
        }
        longing.repath = REPATH;
        let target = if let Some(foe) = foe {
            if position.0.distance(foe.position) <= CLOSE {
                mover.stop();
                continue;
            }
            let center = goal.unwrap_or(boss.home);
            center + (foe.position - center).clamp_length_max(TETHER)
        } else if let Some(flame) = goal {
            longing.repath = HOPS[0];
            longing.angle += 0.9;
            flame + Vec2::from_angle(longing.angle) * ORBIT
        } else {
            longing.repath = HOPS[1];
            longing.is_wandering = true;
            let angle = rng.unit() * std::f32::consts::TAU;
            boss.home + Vec2::from_angle(angle) * rng.unit().sqrt() * WANDER
        };
        mover.go_to(&map, position.0, target);
    }
}

/// Its spells in the order in which it prefers them, at a certain distance. The
/// dive is wasted on who is already under its wings.
fn spells(gap: f32) -> [SpellId; 3] {
    if gap > 3.0 {
        [SpellId::Swoop, SpellId::WingDust, SpellId::Gale]
    } else {
        [SpellId::WingDust, SpellId::Gale, SpellId::Swoop]
    }
}

fn cast(
    requests: &mut MessageWriter<CastRequest>,
    mover: &mut Mover,
    caster: Entity,
    spell: SpellId,
    aim: Aim,
) {
    mover.stop();
    requests.write(CastRequest { caster, spell, aim });
}

fn is_in_room(boss: &Boss, at: Vec2) -> bool {
    at.distance(boss.home) <= boss.arena
}

/// Lights every brazier of the room, or puts them all out.
fn light_room(commands: &mut Commands, braziers: &mut Braziers, boss: &Boss, is_lit: bool) {
    for (entity, at, owner, mut fixture, _) in braziers {
        if owner.0 == boss.slot
            && is_in_room(boss, at.0)
            && matches!(*fixture, Fixture::Brazier { .. })
        {
            switch(commands, entity, &mut fixture, is_lit);
        }
    }
}

/// Small moths around the great one. They are no more to kill for the boss to
/// wake up: it is already awake.
fn call(commands: &mut Commands, map: &Map, rng: &mut Rng, slot: Slot, from: Vec2, count: usize) {
    let turn = rng.unit() * std::f32::consts::TAU;
    for index in 0..count {
        let angle = turn + std::f32::consts::TAU * index as f32 / count as f32;
        let spot = tile_center(tile_of(from + Vec2::from_angle(angle) * 2.5));
        let is_free = map.is_walkable(tile_of(spot)) && !map.has_barrier(from, spot);
        let home = if is_free { spot } else { from };
        commands.spawn((
            Actor::new(ActorKind::Moth, home),
            Minion::new(None, home),
            Called,
            Belongs(slot),
            DespawnOnExit(AppState::Playing),
        ));
    }
}

fn dismiss(commands: &mut Commands, called: &Query<(Entity, &Belongs), With<Called>>, slot: Slot) {
    for (moth, _) in called.iter().filter(|(_, owner)| owner.0 == slot) {
        commands.entity(moth).try_despawn();
    }
}

/// What its wings blow on goes out.
pub(super) fn beat_wings(
    mut commands: Commands,
    mut events: MessageReader<CombatEvent>,
    mut braziers: Query<(Entity, &Position, &mut Fixture)>,
) {
    /// Of the bowl of a brazier.
    const RADIUS: f32 = 0.4;
    for event in events.read() {
        let CombatEvent::Step {
            spell: SpellId::SnuffingWings,
            area,
            ..
        } = event
        else {
            continue;
        };
        for (entity, at, mut fixture) in &mut braziers {
            if matches!(*fixture, Fixture::Brazier { is_lit: true }) && area.touches(at.0, RADIUS) {
                switch(&mut commands, entity, &mut fixture, false);
            }
        }
    }
}

type Fallen<'w, 's> = Query<'w, 's, (&'static Boss, &'static mut Longing), Added<Dead>>;

/// When it dies the small ones go away, and all its lights come back.
pub(super) fn fall(
    mut commands: Commands,
    mut fallen: Fallen,
    mut braziers: Braziers,
    called: Query<(Entity, &Belongs), With<Called>>,
) {
    for (boss, mut longing) in &mut fallen {
        longing.is_awake = false;
        light_room(&mut commands, &mut braziers, boss, true);
        dismiss(&mut commands, &called, boss.slot);
    }
}
