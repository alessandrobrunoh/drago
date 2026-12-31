//! What who plays asks for. The orders become the same messages that a server
//! receives, so the rules check them in the same way. The server says nothing
//! about what it refuses: here the reason is found before.

use bevy::prelude::*;
use bevy_replicon::prelude::FromClient;
use drago_clash::army::Army;
use drago_rules::{
    actors::player::PlayerCommand,
    battle::Team,
    combat::{
        cast::{Aim, Cooldowns, Refusal, check},
        damage::Dead,
        definition::{Side, Targeting},
        mana::Mana,
        shove::Shove,
        spells::SpellId,
        status::Statuses,
    },
    config::CAST_BUFFER,
    items::inventory::{Inventory, SpellKey},
};
use serde::Deserialize;

use crate::{battle::People, events::Event, info::Point};

/// `Command` of the page.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Command {
    Move {
        to: Point,
        held: bool,
    },
    Cast {
        slot: usize,
        at: Point,
        second: Option<Point>,
        target: Option<usize>,
    },
    Attack {
        target: usize,
    },
    Stop,
}

/// Passes an order of the hero to the rules, or says why it is useless.
pub fn give(world: &mut World, people: &People, command: Command) -> Result<(), Event> {
    // Who only watches gives no orders.
    let Some(hero) = people.hero else {
        return Ok(());
    };
    let (who, slot) = match command {
        Command::Cast { slot, .. } => (people.all[hero], Some(slot)),
        _ => (people.all[hero], None),
    };
    let refuse = |text| Event::Refused { slot, text };
    if world.get::<Dead>(who).is_some() {
        // Clicks on the ground go on after a death: only a key gets an answer.
        return slot.map_or(Ok(()), |_| Err(refuse("Sei a terra")));
    }
    let message = match command {
        Command::Move { to, held: false } => PlayerCommand::MoveTo(to.into()),
        Command::Move { to, held: true } => PlayerCommand::KeepMoving(to.into()),
        Command::Stop => PlayerCommand::Stop,
        Command::Attack { target } => {
            let target = target_of(world, people, hero, Some(target), Side::Hostile);
            PlayerCommand::Attack(target.map_err(refuse)?)
        }
        Command::Cast {
            slot,
            at,
            second,
            target,
        } => {
            let (spell, targeting) = ready(world, who, slot).map_err(refuse)?;
            let unit = match targeting {
                Targeting::Unit(side) => {
                    Some(target_of(world, people, hero, target, side).map_err(refuse)?)
                }
                _ => None,
            };
            PlayerCommand::Cast {
                spell,
                aim: Aim {
                    point: at.into(),
                    second_point: second.map(Vec2::from),
                    unit,
                },
            }
        }
    };
    let client_id = world.resource::<Army>().minds[hero].client;
    world.write_message(FromClient { client_id, message });
    Ok(())
}

/// The spell of a key, if it can start now or in a moment.
fn ready(world: &World, who: Entity, slot: usize) -> Result<(SpellId, Targeting), &'static str> {
    const NOTHING: &str = "Nessuna abilità su questo tasto";
    let (Some(inventory), Some(cooldowns), Some(statuses)) = (
        world.get::<Inventory>(who),
        world.get::<Cooldowns>(who),
        world.get::<Statuses>(who),
    ) else {
        return Err(NOTHING);
    };
    let spell = SpellKey::ALL
        .get(slot)
        .and_then(|key| inventory.spell(*key, false))
        .ok_or(NOTHING)?;
    let rune = inventory.weapon_rune(false).filter(|_| spell.is_runic());
    let def = spell.runic_def(rune);
    let mana = world.get::<Mana>(who);
    match check(
        spell,
        rune,
        cooldowns,
        mana,
        statuses,
        world.get::<Shove>(who),
    ) {
        // The rules keep it for the little that is left, but not without mana.
        Err(Refusal::Cooldown) if cooldowns.remaining(spell) <= CAST_BUFFER => {
            if mana.is_some_and(|mana| !mana.affords(def)) {
                return Err(Refusal::Mana.text());
            }
        }
        Err(refusal) => return Err(refusal.text()),
        Ok(()) => {}
    }
    Ok((spell, def.targeting))
}

/// Who is aimed at. A spell for friends without a target is for the hero.
fn target_of(
    world: &World,
    people: &People,
    hero: usize,
    target: Option<usize>,
    side: Side,
) -> Result<Entity, &'static str> {
    let target = match (target, side) {
        (Some(target), _) => target,
        (None, Side::Allied) => hero,
        (None, Side::Hostile) => return Err("Scegli un nemico"),
    };
    let entity = *people.all.get(target).ok_or("Bersaglio non valido")?;
    let team = |number: usize| -> Team { world.resource::<Army>().minds[number].side };
    let is_friend = team(target) == team(hero);
    if is_friend != (side == Side::Allied) {
        return Err(match side {
            Side::Allied => "Scegli un alleato",
            Side::Hostile => "Scegli un nemico",
        });
    }
    if world.get::<Dead>(entity).is_some() {
        return Err("Il bersaglio è a terra");
    }
    Ok(entity)
}
