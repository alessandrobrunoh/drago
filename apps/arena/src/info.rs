//! What the page knows from the start: the field, who fights and everything that
//! they can cast. Later the spells and the statuses are only numbers.

use bevy::prelude::*;
use drago_clash::{
    army::Mind,
    battle::LINEUP,
    field::{DEPTH, WIDTH},
};
use drago_rules::{
    combat::{
        definition::{Delivery, Effect, Look, Motion, Shape, Side, SpellDef, Targeting},
        spells::{SpellId, StatusId},
    },
    items::catalog::{ItemId, Rune},
};
use serde::Serialize;

use crate::options::{role_key, weapon_key};

pub type Point = [f32; 2];

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BattleInfo {
    center: Point,
    depth: f32,
    width: f32,
    lineup: f32,
    fighters: Vec<FighterInfo>,
    spells: Vec<SpellInfo>,
    statuses: Vec<StatusInfo>,
    hero: Option<usize>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FighterInfo {
    id: usize,
    side: u8,
    role: &'static str,
    rune: &'static str,
    weapon: &'static str,
    armor: &'static str,
    party: u32,
    spells: [usize; 6],
    is_hero: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SpellInfo {
    key: &'static str,
    name: &'static str,
    description: String,
    rune: Option<&'static str>,
    look: &'static str,
    mana: f32,
    cooldown: f32,
    cast_time: f32,
    range: f32,
    targeting: &'static str,
    shape: Outline,
    helps: bool,
    harms: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct StatusInfo {
    key: &'static str,
    name: &'static str,
    is_debuff: bool,
}

/// A shape as the page draws it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Outline {
    Unit,
    Circle { radius: f32 },
    Cone { length: f32, angle: f32 },
    Line { length: f32, width: f32 },
    Wall { length: f32, width: f32 },
}

impl From<Shape> for Outline {
    fn from(shape: Shape) -> Self {
        match shape {
            Shape::Unit | Shape::Contact => Self::Unit,
            Shape::Circle { radius } => Self::Circle { radius },
            Shape::Cone { length, angle } => Self::Cone { length, angle },
            Shape::Path { length, width } | Shape::Line { length, width } => {
                Self::Line { length, width }
            }
            Shape::Wall { length, width } => Self::Wall { length, width },
        }
    }
}

impl Outline {
    /// Where a spell can strike, before it leaves. What flies has steps only on
    /// who it touches, so its way is shown instead.
    pub fn of(def: &SpellDef) -> Self {
        match def.delivery {
            Delivery::Area => def
                .steps
                .first()
                .map_or(Self::Unit, |step| step.shape.into()),
            Delivery::Projectile { count, angle, .. } if count > 1 => Self::Cone {
                length: def.range,
                angle,
            },
            Delivery::Projectile { width, .. } => Self::Line {
                length: def.range,
                width,
            },
            Delivery::Wave { .. } => Self::Circle { radius: def.range },
        }
    }
}

/// Every spell of a battle with the rune it is cast with. The place of each one
/// is its number for the page.
#[derive(Default)]
pub struct Catalog(Vec<(SpellId, Option<Rune>)>);

impl Catalog {
    pub fn of(minds: &[Mind]) -> Self {
        let mut catalog = Self::default();
        for mind in minds {
            for spell in mind.build.keys() {
                let entry = (spell, rune_of(spell, mind.build.rune));
                if !catalog.0.contains(&entry) {
                    catalog.0.push(entry);
                }
            }
        }
        catalog
    }

    /// Missing for what nobody has on a key.
    pub fn find(&self, spell: SpellId, rune: Option<Rune>) -> Option<usize> {
        self.0.iter().position(|entry| *entry == (spell, rune))
    }
}

/// The rune changes only the spells of the weapon.
pub fn rune_of(spell: SpellId, rune: Rune) -> Option<Rune> {
    spell.is_runic().then_some(rune)
}

pub fn status_number(status: StatusId) -> usize {
    status as usize
}

pub fn describe(center: Vec2, minds: &[Mind], catalog: &Catalog) -> BattleInfo {
    let fighters = minds
        .iter()
        .enumerate()
        .map(|(id, mind)| FighterInfo {
            id,
            side: mind.side as u8,
            role: role_key(mind.role()),
            rune: rune_key(mind.build.rune),
            weapon: weapon_key(mind.build.weapon),
            armor: armor_key(mind.build.armor.0),
            party: mind.party,
            spells: mind.build.keys().map(|spell| {
                catalog
                    .find(spell, rune_of(spell, mind.build.rune))
                    .expect("the catalog comes from the same fighters")
            }),
            is_hero: mind.is_played,
        })
        .collect();
    BattleInfo {
        center: center.to_array(),
        depth: DEPTH,
        width: WIDTH,
        lineup: LINEUP,
        fighters,
        spells: catalog
            .0
            .iter()
            .map(|&(spell, rune)| spell_info(spell, rune))
            .collect(),
        statuses: StatusId::ALL
            .into_iter()
            .map(|status| StatusInfo {
                key: status.key(),
                name: status.def().name,
                is_debuff: status.def().is_debuff,
            })
            .collect(),
        hero: minds.iter().position(|mind| mind.is_played),
    }
}

fn spell_info(spell: SpellId, rune: Option<Rune>) -> SpellInfo {
    let def = spell.runic_def(rune);
    let affects = |side: Side| {
        let trail = def.trail.map_or(&[][..], |trail| trail.effects);
        let touches = |effect: &Effect| effect.side == side && !effect.on_caster;
        def.effects().chain(trail).any(touches)
    };
    let harms = affects(Side::Hostile);
    SpellInfo {
        key: spell.key(),
        name: def.name,
        description: def.describe(),
        rune: rune.map(rune_key),
        look: look_key(def.look),
        mana: def.mana,
        cooldown: cooldown(def),
        cast_time: def.cast_time,
        range: range(def),
        targeting: match def.targeting {
            Targeting::Caster => "caster",
            Targeting::Unit(Side::Hostile) => "enemy",
            Targeting::Unit(Side::Allied) => "ally",
            Targeting::Ground => "ground",
            Targeting::Direction => "direction",
            Targeting::TwoPoints => "twoPoints",
        },
        shape: Outline::of(def),
        // What only moves who casts it is a help too.
        helps: affects(Side::Allied) || !harms,
        harms,
    }
}

/// The longest wait on the key after the spell. A sequence and what is switched
/// on have their own.
pub fn cooldown(def: &SpellDef) -> f32 {
    let toggle = def.toggle.map(|toggle| toggle.cooldown);
    let recast = def
        .recast
        .and_then(|recast| recast.cooldowns.last().copied());
    toggle.or(recast).unwrap_or(def.cooldown)
}

/// Farthest point that can be aimed at, or the way of who jumps.
fn range(def: &SpellDef) -> f32 {
    match def.motion {
        Some(
            Motion::Dash { distance, .. }
            | Motion::Blink { distance }
            | Motion::Dodge { distance, .. },
        ) if def.range <= 0.0 => distance,
        _ => def.range,
    }
}

fn rune_key(rune: Rune) -> &'static str {
    match rune {
        Rune::Fire => "fire",
        Rune::Stone => "stone",
        Rune::Holy => "holy",
        Rune::Arcane => "arcane",
    }
}

fn armor_key(armor: ItemId) -> &'static str {
    match armor {
        ItemId::PlateArmor3 => "plate",
        ItemId::LeatherJacket3 => "leather",
        _ => "cloth",
    }
}

fn look_key(look: Look) -> &'static str {
    match look {
        Look::Slash => "slash",
        Look::Arrow => "arrow",
        Look::Light => "light",
        Look::Fire => "fire",
        Look::Frost => "frost",
        Look::Dark => "dark",
        Look::Stone => "stone",
        Look::Rage => "rage",
        Look::Leaf => "leaf",
        Look::Arcane => "arcane",
    }
}
