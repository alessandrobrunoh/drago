//! Who enters a battle and who leaves it.

use bevy::prelude::*;

use super::{LastTicket, Queued, ReturnPoint, Score, Team};
use crate::{
    actors::{
        Mover, Position,
        player::{Order, Queue, Respawning},
    },
    combat::{
        attack::AutoAttack,
        cast::{ActiveSpell, Casting, Channeling, Cooldowns, Standing},
        crowd::Assailants,
        damage::{Dead, Health, Shielded},
        fight::{Fight, InCombat},
        mana::Mana,
        shove::Shove,
        status::Statuses,
    },
    gathering::Gathering,
    items::{chest::AtChest, crafting::AtCrafter},
    mounts::{Calling, Riding, Wounds},
    social::tell,
};

/// A person asks to play the next battle.
pub(crate) fn join(world: &mut World, player: Entity) {
    if world.get::<Team>(player).is_some() || world.get::<Queued>(player).is_some() {
        return;
    }
    let mut last = world.resource_mut::<LastTicket>();
    last.0 = last.0.wrapping_add(1);
    let ticket = Queued(last.0);
    world.entity_mut(player).insert(ticket);
    tell(world, player, "Sei in coda per la battaglia");
}

/// A person gives up, before or during the battle.
pub(crate) fn leave(world: &mut World, player: Entity) {
    if world.entity_mut(player).take::<Queued>().is_some() {
        tell(world, player, "Non sei più in coda");
    } else if world.get::<Team>(player).is_some() {
        go_home(world, player);
    }
}

/// Moves a player and makes them as good as new, without anything pending.
fn renew(world: &mut World, player: Entity, to: Vec2) {
    // Some spells follow who cast them, or who they were aimed at.
    let pending: Vec<Entity> = world
        .query::<(Entity, &ActiveSpell)>()
        .iter(world)
        .filter(|(_, spell)| spell.caster == player || spell.aim.unit == Some(player))
        .map(|(entity, _)| entity)
        .collect();
    for spell in pending {
        world.despawn(spell);
    }
    let mut player = world.entity_mut(player);
    player
        .remove::<(
            Casting,
            Channeling,
            Standing,
            Shove,
            AtChest,
            InCombat,
            Dead,
            Respawning,
            Shielded,
        )>()
        .remove::<(Riding, Calling, AtCrafter, Gathering)>()
        .insert((
            Wounds::default(),
            Position(to),
            Mover::default(),
            Order::None,
            Queue::default(),
            AutoAttack::default(),
            Fight::default(),
            Assailants::default(),
        ));
    if let Some(mut health) = player.get_mut::<Health>() {
        health.current = health.max;
    }
    if let Some(mut mana) = player.get_mut::<Mana>() {
        mana.current = mana.max;
    }
    if let Some(mut statuses) = player.get_mut::<Statuses>() {
        statuses.clear();
    }
    if let Some(mut cooldowns) = player.get_mut::<Cooldowns>() {
        cooldowns.clear();
    }
}

pub(super) fn enter(world: &mut World, player: Entity, team: Team, spot: Vec2) {
    let Some(position) = world.get::<Position>(player).copied() else {
        return;
    };
    renew(world, player, spot);
    world.entity_mut(player).remove::<Queued>().insert((
        team,
        Score::default(),
        ReturnPoint(position.0),
    ));
}

pub(super) fn go_home(world: &mut World, player: Entity) {
    let Some(home) = world.get::<ReturnPoint>(player).copied() else {
        return;
    };
    renew(world, player, home.0);
    world
        .entity_mut(player)
        .remove::<(Team, Score, ReturnPoint)>();
}

/// Places inside a base, so that companions do not start on top of each other.
pub(super) fn spot(team: Team, index: usize) -> Vec2 {
    let angle = index as f32 * 2.4;
    team.base() + Vec2::from_angle(angle) * (index as f32).sqrt() * 1.4
}
