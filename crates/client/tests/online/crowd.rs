//! How much work a full battle, a crowded city and ten full dungeons are for the
//! server.
//!
//! `cargo test --release -p drago-client --test online -- --ignored --nocapture full_battle`,
//! then the same with `crowded_city` and with `busy_dungeons`.

use std::time::{Duration, Instant};

use bevy::prelude::*;
use drago_client::{
    actors::{
        Position,
        enemies::Minion,
        player::{Order, PlayerCommand},
    },
    battle::Team,
    combat::{
        cast::{Aim, Cooldowns},
        damage::Health,
        fight::InCombat,
        mana::Mana,
        spells::SpellId,
    },
    config::PIECES,
    dungeons::{Fixture, Inside, Slot as DungeonSlot},
    items::{
        catalog::{ItemId, Slot, Source},
        inventory::{Inventory, Place},
    },
    mounts::Riding,
    world::{grid::Map, island::ISLAND},
};
use drago_rules::gathering::{Deposit, Gathering};

use crate::network::{Network, START, find};

const PEOPLE: u64 = 20;
/// Longest step accepted for 99 steps out of 100. A step is 16.7 ms long.
const LONGEST: Duration = Duration::from_millis(8);

/// Everybody fights around the middle tower, at arm's length, all the time.
#[test]
#[ignore = "measures time: run it alone and in release"]
fn full_battle() {
    let mut net = Network::new();
    for id in 1..=PEOPLE {
        let person = net.join(id, START + Vec2::X * (id as f32 * 1.5));
        for spell in [SpellId::RunicSpin, SpellId::RunicDance] {
            net.people[person].order(PlayerCommand::ChooseSpell {
                place: Place::Equipped(Slot::Weapon),
                spell,
            });
        }
    }
    net.battle();
    for id in 1..=PEOPLE {
        assert!(net.on_server::<Team>(id).is_some());
        let angle = id as f32 * std::f32::consts::TAU / PEOPLE as f32;
        net.place(id, ISLAND.center + Vec2::from_angle(angle) * 2.5);
    }

    let mut times = Vec::new();
    for step in 0..60 * 20 {
        for (index, person) in net.people.iter_mut().enumerate() {
            // Ten orders per second each, like someone who never stops clicking.
            if (step + index) % 6 != 0 {
                continue;
            }
            let angle = (step / 6 + index) as f32;
            let point = ISLAND.center + Vec2::from_angle(angle) * 3.0;
            person.order(PlayerCommand::MoveTo(point));
            if (step / 6) % 4 == 0 {
                let aim = Aim {
                    point,
                    second_point: None,
                    unit: None,
                };
                for spell in [SpellId::RunicSpin, SpellId::RunicDance] {
                    person.order(PlayerCommand::Cast { spell, aim });
                }
            }
        }
        if step % 30 == 0 {
            // Without pauses, and without anybody lying on the ground.
            for id in 1..=PEOPLE {
                let player = find(&mut net.server, id).expect("in the battle");
                let world = net.server.world_mut();
                world.get_mut::<Cooldowns>(player).unwrap().clear();
                let mut mana = world.get_mut::<Mana>(player).unwrap();
                mana.current = mana.max;
                let mut health = world.get_mut::<Health>(player).unwrap();
                health.current = health.max;
                // Half of them ride, and their animals never fall.
                if id % 2 == 0 {
                    let animal = ItemId::Horse;
                    let health = Health::full(300.0);
                    world.entity_mut(player).insert(Riding { animal, health });
                }
            }
        }
        let start = Instant::now();
        net.server.update();
        times.push(start.elapsed());
        for person in &mut net.people {
            person.0.update();
        }
    }
    let seen = net.people[0].position(2);
    assert!(seen.is_some_and(|at| at.distance(ISLAND.center) < 30.0));
    assert!(net.on_server::<Position>(1).is_some());
    check(times);
}

/// Everybody gathers in front of the gate, from deposits that never end.
#[test]
#[ignore = "measures time: run it alone and in release"]
fn crowded_city() {
    let mut net = Network::in_city();
    let veins: Vec<(IVec2, Vec2)> = [Source::Wood, Source::Stone, Source::Ore]
        .into_iter()
        .flat_map(|source| net.veins(source))
        .collect();
    let place = |index: usize| veins[index % veins.len()];
    for id in 1..=PEOPLE {
        net.join(id, place(id as usize - 1).1);
    }

    let mut times = Vec::new();
    for step in 0..60 * 20 {
        if step % 30 == 0 {
            for index in 0..net.people.len() {
                if net.on_server::<Gathering>(index as u64 + 1).is_none() {
                    net.people[index].order(PlayerCommand::Gather(place(index).0));
                }
            }
            let world = net.server.world_mut();
            for mut deposit in world.query::<&mut Deposit>().iter_mut(world) {
                deposit.left = PIECES - 1;
            }
        }
        let start = Instant::now();
        net.server.update();
        times.push(start.elapsed());
        for person in &mut net.people {
            person.0.update();
        }
    }
    let bag = net.on_server::<Inventory>(1).unwrap();
    assert!(bag.count(ItemId::LightWood) > 0);
    check(times);
}

/// Ten copies full of enemies, with two people in each one, on different floors
/// and always in the middle of a fight.
#[test]
#[ignore = "measures time: run it alone and in release"]
fn busy_dungeons() {
    const COPIES: usize = 10;
    let mut net = Network::with(|server| {
        let spots = (0..64).map(|index| Vec2::new((index % 8) as f32, (index / 8) as f32));
        let mut map = server.world_mut().resource_mut::<Map>();
        map.portals = spots
            .map(|spot| Vec2::new(60.5, 420.5) + spot * 50.0)
            .collect();
    });
    let copies: Vec<DungeonSlot> = DungeonSlot::all().take(COPIES).collect();
    for id in 1..=PEOPLE {
        net.join(id, START + Vec2::X * (id as f32 * 1.5));
    }
    net.seconds(1.0);
    let world = net.server.world_mut();
    let mut fixtures = world.query::<(Entity, &Fixture, &Position)>();
    let portals: Vec<(Entity, Fixture, Vec2)> = fixtures
        .iter(world)
        .map(|(entity, fixture, at)| (entity, *fixture, at.0))
        .collect();
    for id in 1..=PEOPLE {
        let slot = copies[id as usize % COPIES];
        let mut all = portals.iter();
        let portal = all.find(|(_, fixture, _)| *fixture == Fixture::Portal(slot));
        let (portal, _, at) = *portal.expect("every copy has a portal");
        net.place(id, at + Vec2::X);
        let player = find(&mut net.server, id).expect("in the world");
        let mut player = net.server.world_mut().entity_mut(player);
        player.insert(Order::Use(portal));
    }
    net.until("everybody is inside", |net| {
        (1..=PEOPLE).all(|id| net.on_server::<Inside>(id).is_some())
    });
    net.seconds(5.0);

    // Next to an enemy in the middle of a floor.
    let places: Vec<Vec2> = (1..=PEOPLE)
        .map(|id| {
            let storeys: Vec<_> = copies[id as usize % COPIES].storeys().collect();
            let storey = storeys[id as usize % storeys.len()];
            let mobs = storey.layout().mobs;
            mobs[mobs.len() / 2].1
        })
        .collect();
    for id in 1..=PEOPLE {
        net.place(id, places[id as usize - 1] + Vec2::splat(0.3));
    }
    let world = net.server.world_mut();
    let enemies = world.query::<&Minion>().iter(world).count();
    println!("{enemies} enemies");
    assert!(enemies > 600);

    let mut times = Vec::new();
    for step in 0..60 * 20 {
        for (index, person) in net.people.iter_mut().enumerate() {
            if (step + index) % 6 != 0 {
                continue;
            }
            let point = places[index] + Vec2::from_angle((step / 6 + index) as f32) * 2.0;
            person.order(PlayerCommand::MoveTo(point));
        }
        if step % 30 == 0 {
            for id in 1..=PEOPLE {
                let player = find(&mut net.server, id).expect("in a dungeon");
                let world = net.server.world_mut();
                let mut health = world.get_mut::<Health>(player).unwrap();
                health.current = health.max;
            }
        }
        let start = Instant::now();
        net.server.update();
        times.push(start.elapsed());
        for person in &mut net.people {
            person.0.update();
        }
    }
    let fighting = (1..=PEOPLE).filter(|id| net.on_server::<InCombat>(*id).is_some());
    assert!(fighting.count() > PEOPLE as usize / 2);
    check(times);
}

fn check(mut times: Vec<Duration>) {
    times.sort_unstable();
    let share = |part: usize| times[times.len() * part / 100];
    let (half, most) = (share(50), share(99));
    println!("server step: half within {half:?}, 99% within {most:?}");
    assert!(most < LONGEST, "{most:?}");
}
