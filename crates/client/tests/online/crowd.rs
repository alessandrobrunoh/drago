//! How much work a full battle is for the server.
//!
//! `cargo test --release -p drago-client --test online -- --ignored --nocapture full_battle`

use std::time::{Duration, Instant};

use bevy::prelude::*;
use drago_client::{
    actors::{Position, player::PlayerCommand},
    battle::Team,
    combat::{
        cast::{Aim, Cooldowns},
        damage::Health,
        mana::Mana,
        spells::SpellId,
    },
    items::{
        catalog::{ItemId, Slot},
        inventory::Place,
    },
    mounts::Riding,
    world::island::ISLAND,
};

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
        for spell in [SpellId::Slash, SpellId::Whirlwind] {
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
                let aim = Aim { point, unit: None };
                for spell in [SpellId::Slash, SpellId::Whirlwind] {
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
    times.sort_unstable();
    let share = |part: usize| times[times.len() * part / 100];
    let (half, most) = (share(50), share(99));
    println!("server step: half within {half:?}, 99% within {most:?}");
    let seen = net.people[0].position(2);
    assert!(seen.is_some_and(|at| at.distance(ISLAND.center) < 30.0));
    assert!(net.on_server::<Position>(1).is_some());
    assert!(most < LONGEST, "{most:?}");
}
