//! How things are after a step: everybody in a few numbers, more about the hero
//! and the score.

use bevy::prelude::*;
use drago_clash::{army::Army, tally::Tally};
use drago_rules::{
    actors::{Facing, Mover, Position},
    battle::Team,
    combat::{
        cast::{Casting, Channeling, Cooldowns},
        damage::{Dead, Health},
        mana::Mana,
        spells::{SpellId, StatusId},
        stats::Stat,
        status::{Statuses, id_of},
    },
};
use serde::Serialize;

use crate::{
    battle::People,
    info::{cooldown, rune_of, status_number},
};

/// Numbers of each fighter, in the order of `FIELD` of the page.
pub const STRIDE: usize = 12;

/// Bits of `FLAG` of the page.
pub mod flag {
    pub const DEAD: u32 = 1 << 0;
    pub const MOVING: u32 = 1 << 1;
    pub const CASTING: u32 = 1 << 2;
    pub const CHANNELLING: u32 = 1 << 3;
    pub const STUNNED: u32 = 1 << 4;
    pub const ROOTED: u32 = 1 << 5;
    pub const SILENCED: u32 = 1 << 6;
    pub const SLOWED: u32 = 1 << 7;
    pub const UNTOUCHABLE: u32 = 1 << 8;
    pub const BURNING: u32 = 1 << 9;
    pub const MARKED: u32 = 1 << 10;
    pub const SURGING: u32 = 1 << 11;
}

pub fn fighters(world: &World, people: &People) -> Vec<f32> {
    let mut numbers = Vec::with_capacity(people.all.len() * STRIDE);
    for &who in &people.all {
        numbers.extend(fighter(world, people, who).unwrap_or([0.0; STRIDE]));
    }
    numbers
}

fn fighter(world: &World, people: &People, who: Entity) -> Option<[f32; STRIDE]> {
    let at = world.get::<Position>(who)?.0;
    let facing = world.get::<Facing>(who)?.0;
    let health = world.get::<Health>(who)?;
    let mana = world.get::<Mana>(who)?;
    let statuses = world.get::<Statuses>(who)?;
    let is_dead = world.get::<Dead>(who).is_some();
    let casting = world.get::<Casting>(who).filter(|_| !is_dead);
    let channel = world.get::<Channeling>(who).filter(|_| !is_dead);
    let is_moving = world.get::<Mover>(who).is_some_and(Mover::is_moving);
    let has = |status: StatusId| statuses.level_of(status.def()) > 0;
    let flags = [
        (is_dead, flag::DEAD),
        (is_moving && !is_dead, flag::MOVING),
        (casting.is_some(), flag::CASTING),
        (channel.is_some(), flag::CHANNELLING),
        (statuses.is_stunned(), flag::STUNNED),
        (statuses.is_rooted(), flag::ROOTED),
        (statuses.is_silenced(), flag::SILENCED),
        (statuses.multiplier(Stat::Speed) < 1.0, flag::SLOWED),
        (statuses.is_untouchable(), flag::UNTOUCHABLE),
        (has(StatusId::RunicBurning), flag::BURNING),
        (has(StatusId::ArcaneMark), flag::MARKED),
        (has(StatusId::ArcaneSurge), flag::SURGING),
    ]
    .into_iter()
    .filter(|(is_on, _)| *is_on)
    .fold(0, |sum, (_, bit)| sum | bit);
    // Something may be thrown while a channel goes on: the cast is what shows.
    let doing = casting
        .map(|casting| (casting.spell, casting.rune, casting.progress()))
        .or(channel.map(|channel| (channel.spell, channel.rune, 1.0 - channel.left())));
    let (spell, progress) = doing.map_or((-1.0, 0.0), |(spell, rune, progress)| {
        let number = people.catalog.find(spell, rune);
        (number.map_or(-1.0, |number| number as f32), progress)
    });
    Some([
        at.x,
        at.y,
        facing.x,
        facing.y,
        health.current,
        health.max,
        mana.current,
        mana.max,
        statuses.shield(),
        flags as f32,
        spell,
        progress,
    ])
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HeroState {
    slots: Vec<SlotState>,
    statuses: Vec<StatusState>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SlotState {
    spell: usize,
    left: f32,
    total: f32,
    can_afford: bool,
    is_on: bool,
}

#[derive(Serialize)]
struct StatusState {
    status: usize,
    left: f32,
    total: f32,
    stacks: u8,
}

pub fn hero(world: &World, people: &People) -> Option<HeroState> {
    let hero = people.hero?;
    let who = people.all[hero];
    let build = &world.resource::<Army>().minds[hero].build;
    let cooldowns = world.get::<Cooldowns>(who)?;
    let mana = world.get::<Mana>(who)?;
    let slot = |spell: SpellId| {
        let rune = rune_of(spell, build.rune);
        let def = spell.runic_def(rune);
        let (left, share) = (cooldowns.remaining(spell), cooldowns.share_left(spell));
        Some(SlotState {
            spell: people.catalog.find(spell, rune)?,
            left,
            // Another spell may have left a longer wait on the same key.
            total: if share > 0.0 {
                left / share
            } else {
                cooldown(def)
            },
            can_afford: mana.affords(def),
            is_on: cooldowns.is_on(spell),
        })
    };
    let statuses = world.get::<Statuses>(who)?.iter().filter_map(|status| {
        Some(StatusState {
            status: status_number(id_of(status.def)?),
            left: status.remaining,
            total: status.duration,
            stacks: status.level(),
        })
    });
    Some(HeroState {
        slots: build.keys().into_iter().filter_map(slot).collect(),
        statuses: statuses.collect(),
    })
}

#[derive(Serialize)]
pub struct Score {
    pub alive: [usize; 2],
    /// Missing until the end, and `null` for a draw.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub winner: Option<Option<u8>>,
}

pub fn score(world: &World) -> Score {
    let minds = &world.resource::<Army>().minds;
    let is_alive = |who: Entity| world.get_entity(who).is_ok_and(|it| !it.contains::<Dead>());
    Score {
        alive: Team::ALL.map(|side| {
            let of_side = minds.iter().filter(|mind| mind.side == side);
            of_side.filter(|mind| is_alive(mind.entity)).count()
        }),
        winner: world
            .resource::<Tally>()
            .over
            .map(|(winner, _)| winner.map(|side| side as u8)),
    }
}

#[derive(Serialize)]
pub struct FighterScore {
    id: usize,
    kills: u32,
    deaths: u32,
    damage: f32,
    healing: f32,
    shielding: f32,
}

pub fn scores(world: &World) -> Vec<FighterScore> {
    let stats = &world.resource::<Tally>().stats;
    stats
        .iter()
        .enumerate()
        .map(|(id, stat)| FighterScore {
            id,
            kills: stat.kills,
            deaths: stat.deaths,
            damage: stat.damage,
            healing: stat.healing,
            shielding: stat.shielding,
        })
        .collect()
}
