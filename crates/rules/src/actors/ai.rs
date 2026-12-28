//! How enemies and dragon choose a spell from their list.

use bevy::prelude::*;

use super::{Body, Player, Position, player::RevivedGrace};
use crate::{
    combat::{
        cast::{self, Aim, Cooldowns, is_walled},
        damage::{Dead, Health, Shielded},
        definition::{EffectKind, Side, Targeting},
        mana::Mana,
        shove::Shove,
        spells::SpellId,
        status::Statuses,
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
    // Who just got up is left alone for a moment.
    (
        With<Player>,
        Without<Dead>,
        Without<Shielded>,
        Without<RevivedGrace>,
    ),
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

pub struct Readiness<'a> {
    pub cooldowns: &'a Cooldowns,
    pub mana: &'a Mana,
    pub statuses: &'a Statuses,
    pub shove: Option<&'a Shove>,
}

/// First spell of the list that is ready and useful right now.
pub fn choose_spell(
    map: &Map,
    spells: &[SpellId],
    from: Vec2,
    ready: Readiness,
    foe: Seen,
    allies: &[Seen],
) -> Option<(SpellId, Aim)> {
    spells.iter().find_map(|&spell| {
        // Pressing a toggle that is on would switch it off.
        if ready.cooldowns.is_on(spell) {
            return None;
        }
        cast::check(
            spell,
            // Enemies carry no runes.
            None,
            ready.cooldowns,
            Some(ready.mana),
            ready.statuses,
            ready.shove,
        )
        .ok()?;
        if is_walled(map, spell.def(), from, foe.position) {
            return None;
        }
        Some((spell, aim(spell, from, foe, allies)?))
    })
}

fn aim(spell: SpellId, from: Vec2, foe: Seen, allies: &[Seen]) -> Option<Aim> {
    let def = spell.def();
    let gap = from.distance(foe.position) - foe.radius;
    let at_foe = Aim {
        point: foe.position,
        second_point: None,
        unit: matches!(def.targeting, Targeting::Unit(_)).then_some(foe.entity),
    };
    let heals = def
        .effects()
        .any(|effect| matches!(effect.kind, EffectKind::Heal(_)) && !effect.on_caster);
    let ally = |range: f32| {
        allies
            .iter()
            .filter(|ally| from.distance(ally.position) <= range + ally.radius)
            .filter(|ally| !heals || ally.health < WOUNDED)
            .min_by(|a, b| a.health.total_cmp(&b.health))
    };
    match def.targeting {
        Targeting::Unit(Side::Allied) => ally(def.range).map(|ally| Aim {
            point: ally.position,
            second_point: None,
            unit: Some(ally.entity),
        }),
        Targeting::Ground if !def.affects(Side::Hostile) => ally(def.range).map(|ally| Aim {
            point: ally.position,
            second_point: None,
            unit: None,
        }),
        // From the foe, onwards, away from who casts.
        Targeting::TwoPoints => (gap <= def.range).then(|| Aim {
            second_point: Some(
                foe.position + (foe.position - from).normalize_or(Vec2::X) * def.reach(),
            ),
            ..at_foe
        }),
        Targeting::Unit(Side::Hostile) | Targeting::Ground => (gap <= def.range).then_some(at_foe),
        Targeting::Direction => (gap <= def.reach() * SAFE_REACH).then_some(at_foe),
        Targeting::Caster => {
            if heals {
                ally(def.reach())?;
            }
            let reach = if def.affects(Side::Hostile) {
                def.reach() * SAFE_REACH
            } else {
                8.0
            };
            (gap <= reach).then_some(at_foe)
        }
    }
}
