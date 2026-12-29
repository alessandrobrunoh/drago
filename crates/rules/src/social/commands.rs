//! What the lines that start with `/` do. Their names and their help are in
//! `crates/content/src/commands`: one that is there and not here does not
//! compile.

use bevy::prelude::*;
use bevy_replicon::prelude::ClientId;
use drago_content::CommandId;

use super::{
    party::{invite, leave_party},
    talk::{is_readable, may_talk, tell},
};
use crate::{
    actors::{
        Actor, ActorKind, Faction, Position,
        enemies::{Called, Fleeting, Minion},
    },
    battle::{Queued, Team, halt},
    combat::{damage::Dead, fight::InCombat},
    config::{MOST_SUMMONED, SUMMONED_AT_ONCE, SUMMONED_TIME},
    dungeons::{Arriving, DungeonId, Inside},
    net::Controller,
    state::AppState,
    world::{
        grid::{Map, tile_of},
        pathfinding::is_line_clear,
    },
};

/// Lets everybody use the commands that only serve to try the game. Who plays
/// alone always can.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct TestCommands;

/// Created by this player with a command.
#[derive(Component, Clone, Copy, Debug)]
struct Summoned(Entity);

pub(super) fn run(world: &mut World, player: Entity, line: &str) {
    if !may_talk(world, player) {
        return;
    }
    if !is_readable(line) {
        tell(world, player, "Messaggio non valido");
        return;
    }
    let line = line.trim();
    let (first, rest) = line.split_once(' ').unwrap_or((line, ""));
    let rest = rest.trim();
    let name = first.strip_prefix('/').unwrap_or(first);
    let Some(command) = CommandId::named(name) else {
        let text = format!("Il comando {first} non esiste. Con /aiuto li leggi tutti");
        tell(world, player, text);
        return;
    };
    if command.def().is_test && !may_test(world, player) {
        tell(world, player, "Comando di prova, spento su questo server");
        return;
    }
    match command {
        CommandId::Guild => crate::siege::guild_command(world, player, rest),
        CommandId::Help => help(world, player),
        CommandId::Invite => invite(world, player, rest),
        CommandId::Leave => leave_party(world, player),
        CommandId::Siege => crate::siege::siege_command(world, player, rest),
        CommandId::Spawn if rest.is_empty() => go_to_start(world, player),
        CommandId::Spawn => summon(world, player, rest),
    }
}

fn may_test(world: &World, player: Entity) -> bool {
    let controller = world.get::<Controller>(player);
    let is_alone = controller.is_some_and(|it| it.0 == Some(ClientId::Server));
    is_alone || world.contains_resource::<TestCommands>()
}

fn help(world: &mut World, player: Entity) {
    let may_test = may_test(world, player);
    for command in CommandId::ALL {
        let def = command.def();
        if may_test || !def.is_test {
            tell(world, player, format!("{}: {}", def.usage, def.help));
        }
    }
}

/// Why neither the player nor new enemies can appear somewhere now.
fn obstacle(world: &World, player: Entity) -> Option<&'static str> {
    let player = world.entity(player);
    if player.contains::<Dead>() {
        Some("Aspetta di rialzarti")
    } else if player.contains::<Team>() || player.contains::<Queued>() {
        Some("Non durante una battaglia")
    } else if player.contains::<Inside>() {
        Some("Non in un dungeon")
    } else if player.contains::<Arriving>() {
        Some("Aspetta un momento: stai arrivando")
    } else {
        None
    }
}

fn go_to_start(world: &mut World, player: Entity) {
    let obstacle = obstacle(world, player).or_else(|| {
        let is_fighting = world.get::<InCombat>(player).is_some();
        is_fighting.then_some("Non in combattimento")
    });
    if let Some(obstacle) = obstacle {
        tell(world, player, obstacle);
        return;
    }
    let start = world.resource::<Map>().start;
    halt(world, player);
    world.entity_mut(player).insert(Position(start));
}

/// The dragon and the bosses need the place where they fight.
fn can_be_summoned(kind: ActorKind) -> bool {
    let is_boss = DungeonId::ALL.iter().any(|it| it.def().boss == kind);
    kind.def().faction == Faction::Enemies && kind != ActorKind::Dragon && !is_boss
}

/// `goblin 3`, as it was written.
fn summon(world: &mut World, player: Entity, wanted: &str) {
    match try_summon(world, player, wanted) {
        Ok(text) | Err(text) => tell(world, player, text),
    }
}

fn try_summon(world: &mut World, player: Entity, wanted: &str) -> Result<String, String> {
    let mut words = wanted.split_whitespace();
    let name = words.next().unwrap_or_default().to_lowercase();
    let kind = ActorKind::from_key(&name).filter(|kind| can_be_summoned(*kind));
    let Some(kind) = kind else {
        let kinds = ActorKind::ALL.into_iter().filter(|it| can_be_summoned(*it));
        let names: Vec<_> = kinds.map(ActorKind::key).collect();
        return Err(format!("Nemici che puoi creare: {}", names.join(", ")));
    };
    let count = words.next().map_or(Ok(1), str::parse::<usize>);
    let count = count
        .ok()
        .filter(|count| (1..=SUMMONED_AT_ONCE).contains(count))
        .ok_or_else(|| format!("Ne puoi creare da 1 a {SUMMONED_AT_ONCE} per volta"))?;
    if let Some(obstacle) = obstacle(world, player) {
        return Err(obstacle.to_owned());
    }
    let from = world.get::<Position>(player).ok_or("Non sei nel mondo")?.0;
    if world.resource::<Map>().is_safe(from) {
        return Err("In città non entrano nemici: esci e riprova".to_owned());
    }
    let alive = world
        .query_filtered::<&Summoned, Without<Dead>>()
        .iter(world)
        .filter(|summoned| summoned.0 == player)
        .count();
    if alive + count > MOST_SUMMONED {
        return Err(format!(
            "Al massimo {MOST_SUMMONED} vivi insieme: ne hai già {alive}"
        ));
    }
    let spots: Vec<Vec2> = spots(world.resource::<Map>(), from).take(count).collect();
    let created = spots.len();
    for spot in spots {
        world.spawn((
            Actor::new(kind, spot),
            Minion::new(None, spot),
            Called,
            Fleeting(SUMMONED_TIME),
            Summoned(player),
            DespawnOnExit(AppState::Playing),
        ));
    }
    match created {
        0 => Err("Qui non c'è posto".to_owned()),
        _ => Ok(format!("{} creati: {created}", kind.def().name)),
    }
}

/// Free places around a point, from the nearest circle, that one can reach in a
/// straight line.
fn spots(map: &Map, from: Vec2) -> impl Iterator<Item = Vec2> {
    const CIRCLES: [(f32, usize); 3] = [(3.0, 8), (4.5, 12), (6.0, 16)];
    CIRCLES
        .into_iter()
        .flat_map(|(radius, places)| {
            (0..places).map(move |index| {
                let turn = std::f32::consts::TAU * index as f32 / places as f32;
                Vec2::from_angle(turn) * radius
            })
        })
        .map(move |way| from + way)
        .filter(move |spot| {
            map.is_walkable(tile_of(*spot))
                && !map.is_safe(*spot)
                && is_line_clear(map, from, *spot)
        })
}
