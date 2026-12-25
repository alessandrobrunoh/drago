//! Several people on the same server, through real network packets.

mod network;
#[path = "../../crates/server/tests/common/mod.rs"]
mod postgres;
mod saves;

use std::time::Duration;

use bevy::prelude::*;
use drago::{
    actors::{
        Mover, Position,
        dragon::{Dragon, DragonPhase, DragonState},
        player::{Order, PlayerCommand},
    },
    combat::{
        cast::{Aim, Cooldowns},
        damage::Health,
        spells::SpellId,
    },
    items::{
        catalog::{ItemId, Slot},
        inventory::{Held, Inventory, Place},
    },
    net::{Controller, Online},
    online::ConnectionProblem,
    state::AppState,
};
use network::{ARENA, Network, START, find, only};

fn take_bow() -> PlayerCommand {
    PlayerCommand::MoveItem {
        from: Place::Bag(0),
        to: Place::Equipped(Slot::Weapon),
    }
}

fn state(net: &Network, person: usize) -> AppState {
    *net.people[person]
        .0
        .world()
        .resource::<State<AppState>>()
        .get()
}

#[test]
fn two_people_see_each_other() {
    let mut net = Network::new();
    let anna = net.join(1, START);
    let bruno = net.join(2, START + Vec2::X * 3.0);
    net.until("they see each other", |net| {
        net.people[anna].player(2).is_some() && net.people[bruno].player(1).is_some()
    });

    // Bruno follows Anna's steps on his own screen.
    let goal = START + Vec2::Y * 4.0;
    net.people[anna].order(PlayerCommand::MoveTo(goal));
    net.until("Bruno sees Anna arrive", |net| {
        net.people[bruno]
            .position(1)
            .is_some_and(|at| at.distance(goal) < 0.3)
    });
    assert_eq!(
        net.on_server::<Position>(2).unwrap().0,
        START + Vec2::X * 3.0
    );

    // The weapon is seen by everybody, the bag only by its owner.
    net.people[anna].order(take_bow());
    net.until("Bruno sees the bow", |net| {
        let seen = net.people[bruno].player(1).unwrap();
        net.people[bruno].get::<Held>(seen) == Some(&Held(Some(ItemId::Bow)))
    });
    let me = net.people[anna].me().unwrap();
    let mine = net.people[anna].get::<Inventory>(me).unwrap();
    assert_eq!(mine.weapon(), Some(ItemId::Bow));
    let seen = net.people[bruno].player(1).unwrap();
    assert!(net.people[bruno].get::<Inventory>(seen).is_none());
    assert!(net.people[bruno].get::<Cooldowns>(seen).is_none());

    // Who walks far away disappears, and comes back into view.
    net.place(1, START + Vec2::X * 120.0);
    net.until("Anna is too far to be seen", |net| {
        net.people[bruno].player(1).is_none()
    });
    assert!(net.people[anna].me().is_some());
    net.place(1, START);
    net.until("Anna is near again", |net| {
        net.people[bruno].player(1).is_some()
    });
}

#[test]
fn two_people_fight_the_same_dragon() {
    let mut net = Network::new();
    let anna = net.join(1, ARENA.center - Vec2::X * 6.0);
    let bruno = net.join(2, ARENA.center - Vec2::X * 6.0 + Vec2::Y);
    for id in [1, 2] {
        let player = find(&mut net.server, id).unwrap();
        net.server
            .world_mut()
            .get_mut::<Health>(player)
            .unwrap()
            .current = 1e9;
    }
    for person in [anna, bruno] {
        net.people[person].order(take_bow());
        net.until("the dragon is on the screen", |net| {
            net.people[person].only::<Dragon>().is_some()
        });
    }

    let health = |person: &mut network::Person| {
        let dragon = person.only::<Dragon>().unwrap();
        person.get::<Health>(dragon).unwrap().current
    };
    for shooter in [anna, bruno] {
        let before = health(&mut net.people[shooter]);
        let dragon = net.people[shooter].only::<Dragon>().unwrap();
        net.people[shooter].order(PlayerCommand::Cast {
            spell: SpellId::Arrow,
            aim: Aim {
                point: ARENA.center,
                unit: Some(dragon),
            },
        });
        net.until("both see the wound", |net| {
            net.people.iter_mut().all(|person| health(person) < before)
        });
    }

    // Anna closes the game in the middle of the fight: Bruno goes on.
    net.people.remove(anna);
    let bruno = 0;
    net.until("the server notices", |net| {
        net.on_server::<Controller>(1) == Some(Controller(None))
    });
    net.seconds(1.0);
    assert!(find(&mut net.server, 1).is_some(), "fleeing is not allowed");
    let dragon = only::<Dragon>(&mut net.server).unwrap();
    let left = net.server.world().get::<Health>(dragon).unwrap();
    assert!(left.fraction() < 1.0);

    // She comes back to the character she left, not to the saved one.
    let abandoned = find(&mut net.server, 1);
    let anna = net.join(1, START);
    assert_eq!(find(&mut net.server, 1), abandoned);
    let at = net.people[anna].position(1).unwrap();
    assert!(at.distance(ARENA.center) < ARENA.radius, "{at}");
    net.server
        .world_mut()
        .get_mut::<Health>(dragon)
        .unwrap()
        .current = 0.0;
    net.until("Bruno sees the open chest", |net| {
        let world = net.people[bruno].0.world();
        world.resource::<DragonState>().phase == DragonPhase::Gone
            && world.resource::<drago::items::chest::Chest>().is_unlocked
    });
}

#[test]
fn two_people_fight_each_other() {
    let mut net = Network::new();
    let anna = net.join(1, START);
    let bruno = net.join(2, START + Vec2::X * 5.0);
    net.people[anna].order(take_bow());
    net.until("Anna sees Bruno and has the bow", |net| {
        net.people[anna].player(2).is_some()
            && net.on_server::<Held>(1) == Some(Held(Some(ItemId::Bow)))
    });
    let target = net.people[anna].player(2).unwrap();
    net.people[anna].order(PlayerCommand::Cast {
        spell: SpellId::Arrow,
        aim: Aim {
            point: START,
            unit: Some(target),
        },
    });
    net.until("both see the wound", |net| {
        net.people.iter_mut().all(|person| {
            let bruno = person.player(2).unwrap();
            person.get::<Health>(bruno).unwrap().fraction() < 1.0
        })
    });

    // Anna sees whom she is chasing, Bruno does not.
    net.people[anna].order(PlayerCommand::Attack(target));
    net.until("Anna attacks", |net| {
        let me = net.people[anna].me().unwrap();
        net.people[anna].get::<Order>(me) == Some(&Order::Attack(target))
    });
    let seen = net.people[bruno].player(1).unwrap();
    assert!(net.people[bruno].get::<Order>(seen).is_none());

    // Whoever was hit cannot save themselves by closing the game.
    net.people.remove(bruno);
    net.until("the server notices", |net| {
        net.on_server::<Controller>(2) == Some(Controller(None))
    });
    net.seconds(1.0);
    assert!(find(&mut net.server, 2).is_some());
}

#[test]
fn the_game_works_with_fifty_milliseconds_of_delay() {
    // Twenty-five in each direction.
    let mut net = Network::with_delay(Duration::from_millis(25));
    let anna = net.join(1, START);
    let bruno = net.join(2, START + Vec2::X * 2.0);
    let goal = START + Vec2::Y * 3.0;
    net.people[anna].order(PlayerCommand::MoveTo(goal));
    let answer = net.until("Anna starts to move", |net| {
        net.people[anna].position(1).unwrap() != START
    });
    // A slow test machine must not fail: a person would accept much less.
    assert!(answer < Duration::from_millis(600), "{answer:?}");
    net.until("Bruno sees her arrive", |net| {
        net.people[bruno]
            .position(1)
            .is_some_and(|at| at.distance(goal) < 0.3)
    });

    net.people[bruno].order(PlayerCommand::Cast {
        spell: SpellId::Slash,
        aim: Aim {
            point: START,
            unit: None,
        },
    });
    net.until("the cooldown starts on Bruno's screen", |net| {
        let me = net.people[bruno].me().unwrap();
        !net.people[bruno]
            .get::<Cooldowns>(me)
            .unwrap()
            .is_ready(SpellId::Slash)
    });
    // From here the clock runs on his computer.
    net.until("the cooldown ends", |net| {
        let me = net.people[bruno].me().unwrap();
        net.people[bruno]
            .get::<Cooldowns>(me)
            .unwrap()
            .is_ready(SpellId::Slash)
    });
}

#[test]
fn a_second_login_takes_the_place_of_the_first() {
    let mut net = Network::new();
    let old = net.join(1, START);
    net.people[old].order(take_bow());
    net.until("the bow is in hand", |net| {
        net.on_server::<Inventory>(1).unwrap().weapon() == Some(ItemId::Bow)
    });
    // What was saved is older than what is in the world, and is ignored.
    let new = net.join(1, START + Vec2::X * 50.0);
    net.until("the first one is out", |net| {
        state(net, old) == AppState::Menu
    });
    let world = net.people[old].0.world();
    assert!(world.resource::<ConnectionProblem>().0.is_some());
    assert!(!world.contains_resource::<Online>());

    let me = net.people[new].me().unwrap();
    assert_eq!(net.people[new].position(1), Some(START));
    let mine = net.people[new].get::<Inventory>(me).unwrap();
    assert_eq!(mine.weapon(), Some(ItemId::Bow));
    net.people[new].order(PlayerCommand::MoveTo(START + Vec2::Y * 2.0));
    net.until("the new one is in command", |net| {
        net.on_server::<Position>(1).unwrap().0 != START
    });
}

#[test]
fn who_is_not_fighting_leaves_at_once() {
    let mut net = Network::new();
    net.join(1, START);
    let bruno = net.join(2, START + Vec2::X);
    net.people.remove(0);
    net.until("Anna is gone", |net| find(&mut net.server, 1).is_none());
    net.until("Bruno is alone", |net| {
        net.people[bruno - 1].player(1).is_none()
    });
}

#[test]
fn a_ticket_from_another_server_is_worthless() {
    let mut net = Network::new();
    let other = Network::new();
    // The right address, with the wrong key.
    let mut forged = other
        .server
        .world()
        .resource::<drago_server::door::Door>()
        .ticket(1)
        .unwrap();
    let real = net
        .server
        .world()
        .resource::<drago_server::door::Door>()
        .ticket(1)
        .unwrap();
    forged.server_addresses = real.server_addresses;
    net.people.push(network::Person::with(forged));
    net.until("the door stays closed", |net| {
        net.people[0]
            .0
            .world()
            .resource::<ConnectionProblem>()
            .0
            .is_some()
    });
    assert!(find(&mut net.server, 1).is_none());
    assert_eq!(state(&net, 0), AppState::Menu);
}

#[test]
fn after_leaving_the_server_one_can_play_alone() {
    let mut net = Network::new();
    let anna = net.join(1, START);
    net.server
        .world_mut()
        .resource_mut::<bevy_replicon_renet::RenetServer>()
        .disconnect_all();
    net.until("back to the menu", |net| state(net, anna) == AppState::Menu);
    let person = &mut net.people[anna];
    assert!(person.player(1).is_none() && person.only::<Dragon>().is_none());

    person
        .0
        .world_mut()
        .resource_mut::<NextState<AppState>>()
        .set(AppState::Playing);
    net.seconds(0.2);
    let person = &mut net.people[anna];
    let me = person.me().expect("the single player is here");
    assert!(person.only::<Dragon>().is_some());
    person.order(PlayerCommand::MoveTo(START + Vec2::X * 2.0));
    net.until("the rules run on this computer", |net| {
        net.people[anna].get::<Position>(me).unwrap().0 != START
    });
    assert!(net.people[anna].get::<Mover>(me).is_some());
}
