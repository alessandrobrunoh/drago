//! The dragon: phases, arena and return. Its spells are ordinary spells.

use bevy::prelude::*;

use super::{
    Actor, ActorKind, Body, Mover, Player, Position,
    ai::{Seen, choose_spell},
};
use crate::{
    combat::{
        cast::{CastRequest, Casting, Cooldowns},
        damage::{Dead, Health, Shielded},
        spells::SpellId,
        status::Statuses,
    },
    config::{DRAGON_DEATH, DRAGON_PAUSE, DRAGON_RESPAWN, DRAGON_WARNING},
    state::AppState,
    world::grid::Map,
};

/// Spells below half health. Above it, those in [`ActorKind::def`].
pub const ENRAGED_SPELLS: &[SpellId] = &[
    SpellId::MeteorRain,
    SpellId::Roar,
    SpellId::FireBreath,
    SpellId::TailSweep,
    SpellId::Claw,
];

/// The dragon walks only in the middle of its arena.
const ROAM: f32 = 7.0;
/// Distance from the player at which it stops walking: within reach of its claw.
const CLOSE: f32 = 2.8;
const REPATH: f32 = 0.4;

#[derive(Component, Debug, Default)]
pub struct Dragon {
    pause: f32,
    repath: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DragonPhase {
    #[default]
    Alive,
    Dying,
    Gone,
    /// The ground shows where it is about to come back.
    Warning,
}

#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct DragonState {
    pub phase: DragonPhase,
    /// Seconds since its death, meaningful only when it is not alive.
    pub since_death: f32,
}

pub(super) fn spawn_dragon(mut commands: Commands, map: Res<Map>, mut state: ResMut<DragonState>) {
    *state = DragonState::default();
    spawn(&mut commands, &map);
}

fn spawn(commands: &mut Commands, map: &Map) {
    commands.spawn((
        Actor::new(ActorKind::Dragon, map.arena.center),
        Dragon::default(),
        Shielded,
        DespawnOnExit(AppState::Playing),
    ));
}

pub fn spells(health: &Health) -> &'static [SpellId] {
    if health.fraction() > 0.5 {
        ActorKind::Dragon.def().spells
    } else {
        ENRAGED_SPELLS
    }
}

type DragonData<'w, 's> = Single<
    'w,
    's,
    (
        Entity,
        &'static Position,
        &'static mut Mover,
        &'static mut Health,
        &'static mut Statuses,
        &'static mut Cooldowns,
        &'static mut Dragon,
        Has<Casting>,
        Has<Shielded>,
    ),
    (Without<Dead>, Without<Player>),
>;

pub(super) fn think(
    mut commands: Commands,
    time: Res<Time>,
    map: Res<Map>,
    player: Single<(Entity, &Position, &Body, &Health, Has<Dead>), With<Player>>,
    dragon: DragonData,
    mut requests: MessageWriter<CastRequest>,
) {
    let (player, player_position, body, player_health, player_dead) = *player;
    let (
        entity,
        position,
        mut mover,
        mut health,
        mut statuses,
        mut cooldowns,
        mut dragon,
        is_casting,
        is_shielded,
    ) = dragon.into_inner();

    // Without an opponent in the arena the fight starts over.
    if player_dead || !map.arena.contains(player_position.0) {
        if !is_shielded {
            commands.entity(entity).insert(Shielded).remove::<Casting>();
            health.current = health.max;
            statuses.clear();
            cooldowns.clear();
            mover.go_to(&map, position.0, map.arena.center);
        }
        return;
    }
    if is_shielded {
        commands.entity(entity).remove::<Shielded>();
        dragon.pause = DRAGON_PAUSE;
    }

    dragon.pause -= time.delta_secs();
    dragon.repath -= time.delta_secs();
    if is_casting || statuses.is_stunned() {
        return;
    }
    let foe = Seen::new(player, player_position, body.0, player_health);
    if dragon.pause <= 0.0
        && let Some((spell, aim)) = choose_spell(spells(&health), position.0, &cooldowns, foe, &[])
    {
        requests.write(CastRequest {
            caster: entity,
            spell,
            aim,
        });
        // It stands still until the last step, then takes a breath.
        let def = spell.def();
        dragon.pause = def.cast_time + def.duration() + DRAGON_PAUSE;
        dragon.repath = def.cast_time + def.duration();
        return;
    }
    if dragon.repath <= 0.0 {
        dragon.repath = REPATH;
        if position.0.distance(foe.position) > CLOSE {
            let center = map.arena.center;
            let target = center + (foe.position - center).clamp_length_max(ROAM);
            mover.go_to(&map, position.0, target);
        } else {
            mover.stop();
        }
    }
}

pub(super) fn update(
    mut commands: Commands,
    time: Res<Time>,
    map: Res<Map>,
    mut state: ResMut<DragonState>,
    fallen: Query<Entity, (With<Dragon>, With<Dead>)>,
) {
    if state.phase == DragonPhase::Alive {
        if !fallen.is_empty() {
            *state = DragonState {
                phase: DragonPhase::Dying,
                since_death: 0.0,
            };
        }
        return;
    }
    state.since_death += time.delta_secs();
    let next = match state.since_death {
        t if t >= DRAGON_RESPAWN => DragonPhase::Alive,
        t if t >= DRAGON_WARNING => DragonPhase::Warning,
        t if t >= DRAGON_DEATH => DragonPhase::Gone,
        _ => DragonPhase::Dying,
    };
    if next == state.phase {
        return;
    }
    if state.phase == DragonPhase::Dying {
        for entity in &fallen {
            commands.entity(entity).despawn();
        }
    }
    if next == DragonPhase::Alive {
        spawn(&mut commands, &map);
    }
    state.phase = next;
}
