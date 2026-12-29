//! What a player asks that needs no walking, and the chat commands that set the
//! test up.

use bevy::{ecs::system::RunSystemOnce, platform::collections::HashMap, prelude::*};
use bevy_replicon::prelude::*;

use super::{Banner, Side, SideId, SideRank, Sides, TerritoryChanges, raise_walls};
use crate::{
    actors::{Player, Position, player::PlayerCommand},
    battle::{Queued, Team, halt},
    combat::damage::Dead,
    dungeons::{Arriving, Inside},
    items::{
        catalog::ItemId,
        inventory::{Inventory, Item},
    },
    mounts::Riding,
    net::Controller,
    social::tell,
    world::{
        grid::{Map, tile_of},
        pathfinding::CLEARANCE,
        territory::{Refusal, Territory},
    },
};

/// Requests of the siege accepted from each person in a single step.
const MOST_COMMANDS: usize = 16;
/// Where `/assedio vai` puts who asks, from the core: outside the west gate.
const ARRIVAL: Vec2 = Vec2::new(-10.0, 0.0);
/// Materials of the kit, for each kind.
const KIT: u8 = 40;

type Besiegers<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Controller,
        &'static Position,
        &'static mut Inventory,
        Option<&'static Side>,
        Has<Banner>,
        Has<Riding>,
        (Has<Dead>, Option<&'static Arriving>),
        (Has<Team>, Has<Queued>, Has<Inside>),
    ),
    With<Player>,
>;

/// Who is in the way of a piece: the dead only while they lie on the ground.
type Standing = Or<(Without<Dead>, With<crate::combat::knocked_out::KnockedOut>)>;

pub(super) fn obey(
    mut commands: Commands,
    mut inbox: MessageReader<FromClient<PlayerCommand>>,
    map: Res<Map>,
    mut territory: ResMut<Territory>,
    mut changes: ResMut<TerritoryChanges>,
    mut players: Besiegers,
    characters: Query<&Position, (With<crate::actors::Body>, Standing)>,
) {
    let Some(plot) = map.plot else {
        inbox.clear();
        return;
    };
    if inbox.is_empty() {
        return;
    }
    let owners: HashMap<ClientId, Entity> = players
        .iter()
        .filter_map(|(entity, controller, ..)| Some((controller.0?, entity)))
        .collect();
    let mut counts: HashMap<ClientId, usize> = HashMap::default();
    // What changed in this step is not yet in the components.
    let mut banners: HashMap<Entity, bool> = HashMap::default();
    for command in inbox.read() {
        if !matches!(
            command.message,
            PlayerCommand::RaiseBanner | PlayerCommand::DeclareSiege | PlayerCommand::Build(_)
        ) {
            continue;
        }
        let count = counts.entry(command.client_id).or_default();
        *count += 1;
        if *count > MOST_COMMANDS {
            continue;
        }
        let Some(&owner) = owners.get(&command.client_id) else {
            continue;
        };
        let Ok((
            entity,
            _,
            position,
            mut inventory,
            side,
            has_banner,
            is_riding,
            (is_dead, arriving),
            (team, queued, inside),
        )) = players.get_mut(owner)
        else {
            continue;
        };
        if is_dead || arriving.is_some_and(Arriving::is_loading) || team || queued || inside {
            continue;
        }
        let side = side.copied();
        let carries = inventory.count(ItemId::FieldBanner) > 0;
        let answer = match command.message {
            PlayerCommand::RaiseBanner => {
                if *banners.get(&entity).unwrap_or(&has_banner) {
                    banners.insert(entity, false);
                    commands.entity(entity).remove::<Banner>();
                    Ok(())
                } else if side.is_none() {
                    Err(Refusal::NoSide.message())
                } else if !carries {
                    Err(Refusal::NoBanner.message())
                } else if is_riding {
                    Err("Non in sella")
                } else {
                    banners.insert(entity, true);
                    commands.entity(entity).insert(Banner);
                    Ok(())
                }
            }
            PlayerCommand::DeclareSiege => territory
                .may_declare(side)
                .and_then(|attacker| {
                    if !carries {
                        Err(Refusal::NoBanner)
                    } else if !plot.contains(position.0) {
                        Err(Refusal::NotOnPlot)
                    } else {
                        territory.declare(attacker);
                        Ok(())
                    }
                })
                .map_err(Refusal::message),
            PlayerCommand::Build(slot) => territory
                .may_build(side, slot)
                .and_then(|kind| {
                    let (material, count) = kind.cost();
                    let is_taken = plot.tiles(usize::from(slot)).any(|at| {
                        characters.iter().any(|position| {
                            let from = tile_of(position.0 - CLEARANCE);
                            let to = tile_of(position.0 + CLEARANCE);
                            (from.x..=to.x).contains(&at.x) && (from.y..=to.y).contains(&at.y)
                        })
                    });
                    if !plot.contains(position.0) {
                        Err(Refusal::NotOnPlot)
                    } else if is_taken {
                        Err(Refusal::Occupied)
                    } else if inventory.count(material) < count {
                        Err(Refusal::NoMaterials)
                    } else {
                        inventory.take(material, count);
                        territory.build(slot);
                        changes.mark();
                        Ok(())
                    }
                })
                .map_err(Refusal::message),
            _ => Ok(()),
        };
        if let Err(message) = answer {
            commands.queue(move |world: &mut World| tell(world, entity, message));
        }
    }
}

/// `/assedio lupi|corvi [recluta]` and `/assedio esci`.
fn join_side(world: &mut World, player: Entity, words: &[&str]) {
    const USAGE: &str = "Scrivi /assedio lupi|corvi [recluta], oppure /assedio esci";
    let Some(id) = world.get::<Player>(player).map(|player| player.id) else {
        return;
    };
    let side = match words {
        ["esci"] => None,
        [name] | [name, "recluta"] => {
            let Some(side) = SideId::from_key(name) else {
                tell(world, player, USAGE);
                return;
            };
            let rank = if words.len() == 1 {
                SideRank::Leader
            } else {
                SideRank::Recruit
            };
            Some(Side { id: side, rank })
        }
        _ => {
            tell(world, player, USAGE);
            return;
        }
    };
    let mut sides = world.resource_mut::<Sides>();
    let text = match side {
        Some(side) => {
            sides.0.insert(id, side);
            let rank = match side.rank {
                SideRank::Leader => "capo",
                SideRank::Recruit => "recluta",
            };
            format!("Ora sei {rank} dei {}", side.id.name())
        }
        None if sides.0.remove(&id).is_some() => "Hai lasciato lo schieramento".to_owned(),
        None => {
            tell(world, player, Refusal::NoSide.message());
            return;
        }
    };
    world.resource_mut::<TerritoryChanges>().mark();
    let mut entity = world.entity_mut(player);
    match side {
        Some(side) => entity.insert(side),
        None => entity.remove::<Side>(),
    };
    tell(world, player, text);
}

/// `/assedio` and what follows it.
pub fn siege_command(world: &mut World, player: Entity, rest: &str) {
    let rest = rest.trim().to_lowercase();
    let words: Vec<&str> = rest.split_whitespace().collect();
    // A side can be chosen before there is a territory.
    if let ["esci"] | ["lupi" | "corvi", ..] = words.as_slice() {
        join_side(world, player, &words);
        return;
    }
    let Some(plot) = world.resource::<Map>().plot else {
        tell(world, player, "Qui non c'è nessun territorio");
        return;
    };
    let text = match rest.as_str() {
        "kit" => give_kit(world, player),
        "vai" => {
            let entity = world.entity(player);
            let obstacle = if entity.contains::<Dead>() {
                Some("Aspetta di rialzarti")
            } else if entity.contains::<Team>() || entity.contains::<Queued>() {
                Some("Non durante una battaglia")
            } else if entity.contains::<Inside>() {
                Some("Non in un dungeon")
            } else if entity.contains::<Arriving>() {
                Some("Aspetta un momento: stai arrivando")
            } else {
                None
            };
            if let Some(obstacle) = obstacle {
                obstacle
            } else {
                halt(world, player);
                let spot = plot.center + ARRIVAL;
                world.entity_mut(player).insert(Position(spot));
                "Sei al territorio"
            }
        }
        "reset" => {
            *world.resource_mut::<Territory>() = Territory::default();
            world.resource_mut::<TerritoryChanges>().mark();
            // The walls go at once.
            if let Err(error) = (&mut *world).run_system_once(raise_walls) {
                error!("the walls could not be updated: {error}");
            }
            "Il territorio è tornato ai Lupi di Brina, senza strutture"
        }
        _ => "Scrivi /assedio lupi|corvi [recluta], oppure /assedio esci|kit|vai|reset",
    };
    tell(world, player, text);
}

fn give_kit(world: &mut World, player: Entity) -> &'static str {
    let Some(mut inventory) = world.get_mut::<Inventory>(player) else {
        return "Non hai uno zaino";
    };
    let items = [
        Item::new(ItemId::Mallet),
        Item::new(ItemId::Pickaxe),
        Item::new(ItemId::FieldBanner),
        Item::stack(ItemId::Limestone, KIT),
        Item::stack(ItemId::LightWood, KIT),
    ];
    let mut is_whole = true;
    for item in items {
        is_whole &= inventory.add(item);
    }
    if is_whole {
        "Hai l'equipaggiamento per l'assedio"
    } else {
        "Zaino pieno: non tutto è entrato"
    }
}
