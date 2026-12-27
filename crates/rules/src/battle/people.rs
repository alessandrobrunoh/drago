//! Who enters a battle and who leaves it.

use bevy::prelude::*;

use super::{LastTicket, Queued, ReturnPoint, Score, Team};
use crate::{
    actors::{
        Mover, Position,
        player::{Executing, Order, Queue, Respawning, RevivedGrace},
    },
    combat::{
        attack::AutoAttack,
        cast::{ActiveSpell, Casting, Channeling, Cooldowns, Standing},
        crowd::Assailants,
        damage::{Dead, Health, Shielded},
        fight::{Fight, InCombat},
        knocked_out::KnockedOut,
        mana::Mana,
        pvp_fight::PvpFight,
        recap::{DamageLedger, DamageRecap},
        shove::Shove,
        status::Statuses,
    },
    config::TEAM_SIZE,
    dungeons::{Arriving, Inside, Using},
    gathering::Gathering,
    items::{chest::AtChest, crafting::AtCrafter, sack::AtSack, vault::AtVault},
    mounts::{Calling, Riding, Wounds},
    social::{Party, tell},
};

/// A person asks to play the next battle, and waits in the room: next to their
/// party, or where there are fewer people.
pub(crate) fn join(world: &mut World, player: Entity) {
    if world.get::<Team>(player).is_some() || world.get::<Queued>(player).is_some() {
        return;
    }
    // Nothing can hurt who waits, so the room is not a way out of a fight.
    if world.get::<InCombat>(player).is_some() || world.get::<Dead>(player).is_some() {
        tell(
            world,
            player,
            "Finisci il combattimento per entrare in coda",
        );
        return;
    }
    // It would be a way out for who is lost in there.
    if world.get::<Inside>(player).is_some() {
        tell(world, player, "Esci dal dungeon per entrare in coda");
        return;
    }
    let party = world.get::<Party>(player).copied();
    let mut friends = None;
    for (queued, other) in world.query::<(&Queued, &Party)>().iter(world) {
        if Some(*other) == party {
            friends = Some(queued.team);
        }
    }
    let [blue, red] = Team::ALL.map(|team| people_in(world, team));
    let lighter = if red < blue { Team::Red } else { Team::Blue };
    let team = [friends, Some(lighter)]
        .into_iter()
        .flatten()
        .find(|team| [blue, red][*team as usize] < TEAM_SIZE);
    let Some(team) = team else {
        tell(world, player, "La sala dell'arena è piena");
        return;
    };
    let mut last = world.resource_mut::<LastTicket>();
    last.0 = last.0.wrapping_add(1);
    let ticket = last.0;
    halt(world, player);
    world.entity_mut(player).insert((
        Queued {
            ticket,
            team,
            is_ready: false,
        },
        Shielded,
    ));
}

/// In the room everybody takes the side they like, while there is a place.
pub(crate) fn choose_team(world: &mut World, player: Entity, team: Team) {
    if people_in(world, team) >= TEAM_SIZE {
        return;
    }
    if let Some(mut queued) = world.get_mut::<Queued>(player)
        && queued.team != team
    {
        queued.team = team;
        // The teams are not those that everybody agreed on.
        queued.is_ready = false;
    }
}

pub(crate) fn get_ready(world: &mut World, player: Entity, is_ready: bool) {
    if let Some(mut queued) = world.get_mut::<Queued>(player) {
        queued.is_ready = is_ready;
    }
}

fn people_in(world: &mut World, team: Team) -> usize {
    world
        .query::<&Queued>()
        .iter(world)
        .filter(|queued| queued.team == team)
        .count()
}

/// A person gives up, before or during the battle.
pub(crate) fn leave(world: &mut World, player: Entity) {
    if world.get::<Queued>(player).is_some() {
        world.entity_mut(player).remove::<(Queued, Shielded)>();
    } else if world.get::<Team>(player).is_some() {
        go_home(world, player);
    }
}

/// Stops whatever a player was doing, spells included.
pub(crate) fn halt(world: &mut World, player: Entity) {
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
    world
        .entity_mut(player)
        .remove::<(Casting, Channeling, Standing, Shove, Calling)>()
        .remove::<(AtChest, AtCrafter, AtSack, AtVault)>()
        .remove::<(Gathering, Using, Arriving, Executing)>()
        .insert((
            Mover::default(),
            Order::None,
            Queue::default(),
            AutoAttack::default(),
        ));
}

/// Moves a player and makes them as good as new, without anything pending.
fn renew(world: &mut World, player: Entity, to: Vec2) {
    halt(world, player);
    let mut player = world.entity_mut(player);
    player
        .remove::<(InCombat, Dead, Respawning, Shielded, Riding)>()
        .remove::<(KnockedOut, PvpFight, RevivedGrace, DamageRecap)>()
        .insert((
            DamageLedger::default(),
            Wounds::default(),
            Position(to),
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
