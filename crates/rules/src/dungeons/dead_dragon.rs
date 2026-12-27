//! Inside the dead dragon: the heart that beats, and the bloats that burst.
//!
//! What a beat, an ember or a burst does is written in their spells. Here is
//! only when they come.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::{Belongs, Boss, Inside};
use crate::{
    GameSet,
    actors::{
        Actor, ActorKind, Player, Position,
        enemies::{Called, Minion},
        movement,
    },
    combat::{
        cast::{Aim, CastRequest, Casting, CombatEvent},
        damage::{Dead, Died, Health, Shielded},
        spells::SpellId,
    },
    social::tell,
    state::AppState,
    world::{
        grid::{Map, tile_center, tile_of},
        random::Rng,
    },
};

/// Seconds from a beat to the next one, for a heart in full health and for one
/// that is about to stop.
const CALM: f32 = 6.2;
const FRANTIC: f32 = 2.7;
/// Time to find a rib before the first one.
const FIRST_BEAT: f32 = 3.0;
/// Seconds between two rains of embers, when there is only one person.
const EMBERS: f32 = 3.6;
/// No embers this close to a beat: people must be free to run.
const BREATH: f32 = 0.6;
/// Shares of health at which the walls open.
const BROODS: [f32; 2] = [0.6, 0.3];
/// Larvae of a brood, besides one for each person.
const BROOD: usize = 2;
const BIGGEST_BROOD: usize = 6;
/// Farthest distance from the heart at which they come out.
const NEST: f32 = 10.5;
/// Share of health below which a bloat swells until it bursts.
const RIPE: f32 = 0.35;

/// What the heart is about to do.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
struct Pulse {
    /// Seconds before the next beat starts to swell.
    beat: f32,
    embers: f32,
    /// Broods already called.
    broods: usize,
}

impl Default for Pulse {
    fn default() -> Self {
        Self {
            beat: FIRST_BEAT,
            embers: FIRST_BEAT / 2.0,
            broods: 0,
        }
    }
}

/// Seconds from a beat to the next one: the weaker the heart, the faster.
pub fn rhythm(health: f32) -> f32 {
    FRANTIC.lerp(CALM, health.clamp(0.0, 1.0))
}

pub(super) fn build(app: &mut App) {
    app.add_systems(
        FixedUpdate,
        (
            wake.in_set(GameSet::World),
            (beat, swell).in_set(GameSet::Decide),
            stay.after(movement::separate).in_set(GameSet::Move),
            (burst, stop).in_set(GameSet::Aftermath),
        ),
    );
}

/// The heart does not think as the other enemies: it does not even walk.
fn wake(mut commands: Commands, bosses: Query<(Entity, &ActorKind), Added<Boss>>) {
    for (entity, kind) in &bosses {
        if *kind == ActorKind::Heart {
            commands
                .entity(entity)
                .remove::<Minion>()
                .insert(Pulse::default());
        }
    }
}

type Hearts<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Boss,
        &'static Health,
        &'static mut Pulse,
        Has<Casting>,
        Has<Shielded>,
    ),
    Without<Dead>,
>;

type People<'w, 's> =
    Query<'w, 's, (Entity, &'static Inside, &'static Position), (With<Player>, Without<Dead>)>;

fn beat(
    mut commands: Commands,
    time: Res<Time>,
    map: Res<Map>,
    mut rng: ResMut<Rng>,
    mut hearts: Hearts,
    people: People,
    brood: Query<(Entity, &Belongs), With<Called>>,
    mut requests: MessageWriter<CastRequest>,
) {
    for (heart, boss, health, mut pulse, is_casting, is_shielded) in &mut hearts {
        if is_shielded {
            // Nobody is there: the next fight starts from the beginning.
            pulse.set_if_neq(Pulse::default());
            for (larva, _) in brood.iter().filter(|(_, owner)| owner.0 == boss.slot) {
                commands.entity(larva).despawn();
            }
            continue;
        }
        let here: Vec<(Entity, Vec2)> = people
            .iter()
            .filter(|(_, inside, at)| {
                inside.slot == boss.slot && at.0.distance(boss.home) <= boss.arena
            })
            .map(|(who, _, at)| (who, at.0))
            .collect();
        if here.is_empty() {
            continue;
        }
        pulse.beat -= time.delta_secs();
        pulse.embers -= time.delta_secs();
        let share = health.fraction();
        let mut ask = |spell, point| {
            requests.write(CastRequest {
                caster: heart,
                spell,
                aim: Aim {
                    point,
                    second_point: None,
                    unit: None,
                },
            });
        };
        if pulse.beat <= 0.0 && !is_casting {
            pulse.beat = rhythm(share);
            ask(SpellId::Heartbeat, boss.home);
        } else if pulse.embers <= 0.0 && pulse.beat > BREATH && !is_casting {
            // The more they are, the more often: each one has the same peace.
            pulse.embers = (EMBERS / here.len() as f32).max(0.6);
            let (_, at) = rng.pick(&here);
            ask(SpellId::Embers, at);
        }
        if BROODS.get(pulse.broods).is_some_and(|next| share <= *next) {
            pulse.broods += 1;
            let count = (BROOD + here.len()).min(BIGGEST_BROOD);
            let turn = rng.unit() * TAU;
            for index in 0..count {
                let angle = turn + TAU * index as f32 / count as f32;
                let home = nest(&map, boss.home, Vec2::from_angle(angle));
                commands.spawn((
                    Actor::new(ActorKind::Grub, home),
                    Minion::new(None, home),
                    Belongs(boss.slot),
                    Called,
                    DespawnOnExit(AppState::Playing),
                ));
            }
            for &(person, _) in &here {
                commands.queue(move |world: &mut World| {
                    tell(world, person, "Le pareti si aprono: arrivano le larve!");
                });
            }
        }
    }
}

/// The free place nearest to the wall, in a direction from the heart.
fn nest(map: &Map, heart: Vec2, way: Vec2) -> Vec2 {
    (0..16)
        .map(|step| tile_center(tile_of(heart + way * (NEST - step as f32 * 0.5))))
        .find(|spot| map.is_walkable(tile_of(*spot)) && !map.has_barrier(heart, *spot))
        .unwrap_or(heart + way * 3.0)
}

/// The others push away from each other. The heart is part of the walls.
fn stay(mut hearts: Query<(&Boss, &mut Position), With<Pulse>>) {
    for (boss, mut position) in &mut hearts {
        position.set_if_neq(Position(boss.home));
    }
}

/// Without its heart, nothing keeps what it called alive.
fn stop(
    mut deaths: MessageReader<Died>,
    hearts: Query<&Boss, With<Pulse>>,
    mut brood: Query<(&Belongs, &mut Health), (With<Called>, Without<Dead>)>,
) {
    for death in deaths.read() {
        let Ok(boss) = hearts.get(death.0) else {
            continue;
        };
        for (owner, mut health) in &mut brood {
            if owner.0 == boss.slot {
                health.current = 0.0;
            }
        }
    }
}

type Bloats<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static ActorKind,
        &'static Position,
        &'static Health,
    ),
    (With<Minion>, Without<Dead>, Without<Casting>),
>;

/// Almost dead, a bloat lets everything go. Whoever kills it in the meantime
/// saves everybody.
fn swell(bloats: Bloats, mut requests: MessageWriter<CastRequest>) {
    for (bloat, kind, position, health) in &bloats {
        if *kind == ActorKind::Bloat && health.fraction() <= RIPE {
            requests.write(CastRequest {
                caster: bloat,
                spell: SpellId::Rupture,
                aim: Aim {
                    point: position.0,
                    second_point: None,
                    unit: None,
                },
            });
        }
    }
}

/// Nothing is left of a bloat after its burst.
fn burst(mut events: MessageReader<CombatEvent>, mut bloats: Query<&mut Health, Without<Dead>>) {
    for event in events.read() {
        if let CombatEvent::Released {
            caster,
            spell: SpellId::Rupture,
            ..
        } = event
            && let Ok(mut health) = bloats.get_mut(*caster)
        {
            health.current = 0.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_weaker_heart_beats_faster_but_always_leaves_time_to_hide() {
        let mut last = f32::INFINITY;
        for part in (0..=10).rev() {
            let period = rhythm(part as f32 / 10.0);
            assert!(period < last);
            last = period;
        }
        let beat = SpellId::Heartbeat.def();
        assert!(last > beat.cast_time + 1.0);
        assert!(beat.cast_time > 1.0, "the warning is too short");
    }
}
