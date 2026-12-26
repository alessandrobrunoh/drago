//! The dragon: phases, arena and return. Its spells are ordinary spells.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::{
    Actor, ActorKind, Mover, Player, Position,
    ai::{LivingPlayers, Readiness, choose_spell, nearest, see_players},
    threat::{Prey, Threat},
};
use crate::{
    combat::{
        attack::AutoAttack,
        cast::{CastRequest, Casting, Channeling, Cooldowns},
        damage::{Dead, Health, Shielded},
        mana::Mana,
        shove::Shove,
        spells::SpellId,
        status::Statuses,
    },
    config::{DRAGON_DEATH, DRAGON_PAUSE, DRAGON_RESPAWN, DRAGON_WARNING},
    gold::Ledger,
    items::{drops::sack_of, sack::Fallen},
    state::AppState,
    world::{grid::Map, random::Rng},
};

/// Spells below half health. Above it, those in [`ActorKind::def`].
pub const ENRAGED_SPELLS: &[SpellId] = &[
    SpellId::Roar,
    SpellId::MeteorRain,
    SpellId::FireBreath,
    SpellId::TailSweep,
    SpellId::Claw,
];

/// The dragon walks only in the middle of its arena.
const ROAM: f32 = 7.0;
/// Distance from its opponent at which it stops walking: within reach of its
/// claw, which is shorter than its auto attack.
const CLOSE: f32 = 2.8;
const REPATH: f32 = 0.4;

#[derive(Component, Debug, Default, Serialize, Deserialize)]
pub struct Dragon {
    #[serde(skip)]
    pause: f32,
    #[serde(skip)]
    repath: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum DragonPhase {
    #[default]
    Alive,
    Dying,
    Gone,
    /// The ground shows where it is about to come back.
    Warning,
}

#[derive(Resource, Clone, Copy, Debug, Default, Serialize, Deserialize)]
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
        Threat::default(),
        Prey::default(),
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
        (Has<Casting>, Has<Channeling>),
        Has<Shielded>,
        &'static mut Mana,
        &'static mut AutoAttack,
        &'static mut Threat,
        Option<&'static Shove>,
    ),
    (Without<Dead>, Without<Player>),
>;

pub(super) fn think(
    mut commands: Commands,
    time: Res<Time>,
    map: Res<Map>,
    players: LivingPlayers,
    dragon: DragonData,
    mut requests: MessageWriter<CastRequest>,
) {
    let (
        entity,
        position,
        mut mover,
        mut health,
        mut statuses,
        mut cooldowns,
        mut dragon,
        (is_casting, is_channeling),
        is_shielded,
        mut mana,
        mut auto,
        mut threat,
        shove,
    ) = dragon.into_inner();

    let players = see_players(&players);
    threat.forget_missing(&players);
    let inside = players
        .iter()
        .filter(|foe| map.arena.contains(foe.position));
    let foe = threat
        .choose(auto.target, inside.clone())
        .or_else(|| nearest(position.0, inside));
    // Without opponents in the arena the fight starts over.
    let Some(foe) = foe else {
        if !is_shielded {
            commands
                .entity(entity)
                .insert(Shielded)
                .remove::<(Casting, Channeling)>();
            *auto = AutoAttack::default();
            threat.clear();
            health.current = health.max;
            mana.current = mana.max;
            statuses.clear();
            cooldowns.clear();
            mover.go_to(&map, position.0, map.arena.center);
        }
        return;
    };
    if is_shielded {
        commands.entity(entity).remove::<Shielded>();
        dragon.pause = DRAGON_PAUSE;
        dragon.repath = 0.0;
    }

    auto.target = Some(foe.entity);
    dragon.pause -= time.delta_secs();
    dragon.repath -= time.delta_secs();
    if is_casting || is_channeling || statuses.is_stunned() {
        return;
    }
    let ready = Readiness {
        cooldowns: &cooldowns,
        mana: &mana,
        statuses: &statuses,
        shove,
    };
    if dragon.pause <= 0.0
        && let Some((spell, aim)) = choose_spell(&map, spells(&health), position.0, ready, foe, &[])
    {
        mover.stop();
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
    fallen: Query<(Entity, &Position), (With<Dragon>, With<Dead>)>,
    mut rng: ResMut<Rng>,
    mut ledger: ResMut<Ledger>,
    mut sacks: MessageWriter<Fallen>,
) {
    if state.phase == DragonPhase::Alive {
        if let Some((_, position)) = fallen.iter().next() {
            sacks.write(sack_of(
                ActorKind::Dragon,
                position.0,
                &mut rng,
                &mut ledger,
            ));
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
        for (entity, _) in &fallen {
            commands.entity(entity).despawn();
        }
    }
    if next == DragonPhase::Alive {
        spawn(&mut commands, &map);
    }
    state.phase = next;
}
