//! How enemies and dragon choose a spell from their list.

use bevy::prelude::*;

use super::{Body, Player, Position};
use crate::{
    combat::{
        cast::{Aim, Cooldowns, is_walled},
        damage::{Dead, Health},
        definition::{EffectKind, Side, Targeting},
        spells::SpellId,
    },
    world::grid::Map,
};

/// Allies below this share of health deserve a healing spell.
const WOUNDED: f32 = 0.7;
/// Direction spells start only when the target is well inside the area.
const SAFE_REACH: f32 = 0.9;

/// A character seen by the AI.
#[derive(Clone, Copy)]
pub struct Seen {
    pub entity: Entity,
    pub position: Vec2,
    pub radius: f32,
    pub health: f32,
}

impl Seen {
    pub fn new(entity: Entity, position: &Position, radius: f32, health: &Health) -> Self {
        Self {
            entity,
            position: position.0,
            radius,
            health: health.fraction(),
        }
    }
}

pub type LivingPlayers<'w, 's> = Query<
    'w,
    's,
    (Entity, &'static Position, &'static Body, &'static Health),
    (With<Player>, Without<Dead>),
>;

pub fn see_players(players: &LivingPlayers) -> Vec<Seen> {
    players
        .iter()
        .map(|(entity, position, body, health)| Seen::new(entity, position, body.0, health))
        .collect()
}

pub fn nearest<'a>(from: Vec2, seen: impl IntoIterator<Item = &'a Seen>) -> Option<Seen> {
    let gap = |seen: &Seen| from.distance_squared(seen.position);
    seen.into_iter()
        .min_by(|a, b| gap(a).total_cmp(&gap(b)))
        .copied()
}

/// First spell of the list that is ready and useful right now.
pub fn choose_spell(
    map: &Map,
    spells: &[SpellId],
    from: Vec2,
    cooldowns: &Cooldowns,
    foe: Seen,
    allies: &[Seen],
) -> Option<(SpellId, Aim)> {
    spells
        .iter()
        .filter(|spell| cooldowns.is_ready(**spell))
        .filter(|spell| !is_walled(map, spell.def(), from, foe.position))
        .find_map(|&spell| Some((spell, aim(spell, from, foe, allies)?)))
}

fn aim(spell: SpellId, from: Vec2, foe: Seen, allies: &[Seen]) -> Option<Aim> {
    let def = spell.def();
    let gap = from.distance(foe.position) - foe.radius;
    let at_foe = Aim {
        point: foe.position,
        unit: Some(foe.entity),
    };
    match def.targeting {
        Targeting::Unit(Side::Allied) => {
            let heals = def
                .effects()
                .any(|effect| matches!(effect.kind, EffectKind::Heal(_)));
            allies
                .iter()
                .filter(|ally| from.distance(ally.position) <= def.range)
                .filter(|ally| !heals || ally.health < WOUNDED)
                .min_by(|a, b| a.health.total_cmp(&b.health))
                .map(|ally| Aim {
                    point: ally.position,
                    unit: Some(ally.entity),
                })
        }
        Targeting::Unit(Side::Hostile) | Targeting::Ground => (gap <= def.range).then_some(at_foe),
        Targeting::Direction => (gap <= def.reach() * SAFE_REACH).then_some(at_foe),
        Targeting::Caster => {
            let reach = if def.affects(Side::Hostile) {
                def.reach() * SAFE_REACH
            } else {
                8.0
            };
            (gap <= reach).then_some(at_foe)
        }
    }
}

/// Distance from which at least one hostile spell of the list can be cast.
/// `None` when a cliff is in the way of them all.
pub fn fighting_distance(map: &Map, spells: &[SpellId], from: Vec2, foe: Vec2) -> Option<f32> {
    spells
        .iter()
        .map(|spell| spell.def())
        .filter(|def| def.affects(Side::Hostile) && !is_walled(map, def, from, foe))
        .map(|def| (def.reach() * SAFE_REACH).max(1.5))
        .reduce(f32::max)
}
