//! Several people on the same server, through real network packets.

mod crowd;
mod latency;
mod market;
mod network;
#[path = "../../../server/tests/common/mod.rs"]
mod postgres;
mod saves;
mod territory;

use std::time::Duration;

use bevy::prelude::*;
use bevy_replicon::prelude::{SendTargets, ToClients};
use drago_client::{
    actors::{
        Mover, Position,
        dragon::{Dragon, DragonPhase, DragonState},
        player::{Order, PlayerCommand},
        threat::Prey,
    },
    battle::{Battle, Phase, Standings, Team},
    combat::{
        cast::{Aim, Cooldowns},
        damage::Health,
        mana::Mana,
        spells::SpellId,
    },
    config::{LONGEST_MESSAGE, MESSAGES, PIECES},
    items::{
        catalog::{ItemId, NpcId, Slot, Source},
        crafting::AtCrafter,
        inventory::{Held, Inventory, Place, Worn},
    },
    mounts::{Calling, Near, Parked, Riding},
    net::{Controller, Online},
    online::{ConnectionProblem, LeaveGame},
    social::{Channel, Companions, Party, Roster, SocialCommand},
    state::AppState,
    world::island::{ISLAND, is_in_the_sky},
};
use drago_rules::gathering::Deposit;
use network::{ARENA, Network, Person, START, find, only};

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

    // What one wears is seen by everybody, the bag only by its owner.
    net.people[anna].order(take_bow());
    net.until("Bruno sees the bow", |net| {
        let seen = net.people[bruno].player(1).unwrap();
        let bruno = &net.people[bruno];
        let has_bow = |worn: &Worn| worn.0.iter().any(|piece| piece.id == ItemId::RunicRecurve);
        bruno.get::<Held>(seen) == Some(&Held(Some(ItemId::RunicRecurve)))
            && bruno.get::<Worn>(seen).is_some_and(has_bow)
    });
    let me = net.people[anna].me().unwrap();
    let mine = net.people[anna].get::<Inventory>(me).unwrap();
    assert_eq!(mine.weapon(), Some(ItemId::RunicRecurve));
    let expected = Worn::from(mine);
    let seen = net.people[bruno].player(1).unwrap();
    assert_eq!(net.people[bruno].get::<Worn>(seen), Some(&expected));
    assert!(net.people[bruno].get::<Inventory>(seen).is_none());
    assert!(net.people[bruno].get::<Cooldowns>(seen).is_none());

    // Everybody sees what a spell costs. Then the mana comes back.
    let aim = Aim {
        point: goal,
        second_point: None,
        unit: None,
    };
    let spell = SpellId::Purify;
    net.people[anna].order(PlayerCommand::Cast { spell, aim });
    for is_paid in [true, false] {
        net.until("the mana changes on both screens", |net| {
            [anna, bruno].into_iter().all(|person| {
                let player = net.people[person].player(1).unwrap();
                let mana = net.people[person].get::<Mana>(player).unwrap();
                (mana.current < mana.max) == is_paid
            })
        });
    }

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
fn two_people_see_the_same_pieces_left() {
    let mut net = Network::in_city();
    let (at, next_to_it) = net.veins(Source::Wood)[0];
    let anna = net.join(1, next_to_it);
    net.join(2, START);
    net.people[anna].order(PlayerCommand::Gather(at));
    let left = PIECES - 2;
    net.until("both read the same number", |net| {
        net.people.iter_mut().all(|person| {
            let deposit = person.only::<Deposit>();
            deposit.and_then(|it| person.get(it)) == Some(&Deposit { at, left })
        })
    });
    let me = net.people[anna].me().unwrap();
    net.until("Anna has the pieces", |net| {
        let mine = net.people[anna].get::<Inventory>(me).unwrap();
        mine.count(ItemId::LightWood) >= 2
    });
}

#[test]
fn a_crafter_serves_who_is_in_front() {
    let mut net = Network::in_city();
    let anna = net.join(1, START);
    let bruno = net.join(2, START + Vec2::X * 3.0);
    // From far away nothing happens.
    let helmet = ItemId::PlateHelmet;
    net.people[bruno].order(PlayerCommand::Craft(helmet));
    net.people[anna].order(PlayerCommand::Talk(NpcId::FreeCrafter));
    let me = net.people[anna].me().unwrap();
    net.until("the window opens for Anna", |net| {
        net.people[anna].get::<AtCrafter>(me) == Some(&AtCrafter(NpcId::FreeCrafter))
    });
    let seen = net.people[bruno].player(1).unwrap();
    assert!(net.people[bruno].get::<AtCrafter>(seen).is_none());

    net.people[anna].order(PlayerCommand::Craft(helmet));
    net.until("the helmet is in the bag", |net| {
        let mine = net.people[anna].get::<Inventory>(me).unwrap();
        mine.count(helmet) == 1
    });
    let other = net.on_server::<Inventory>(2).unwrap();
    assert_eq!(other.count(helmet), 0);
    net.people[anna].order(PlayerCommand::CloseCrafter);
    net.until("the window closes", |net| {
        net.people[anna].get::<AtCrafter>(me).is_none()
    });
}

#[test]
fn everybody_sees_the_animals() {
    let mut net = Network::new();
    let anna = net.join(1, START);
    let bruno = net.join(2, START + Vec2::X * 3.0);
    net.people[anna].order(PlayerCommand::Mount);
    net.until("Anna waits for the horse", |net| {
        let me = net.people[anna].me().unwrap();
        net.people[anna].get::<Calling>(me).is_some()
    });
    net.seconds(1.0);
    // The clock runs on the computer of the player too.
    let me = net.people[anna].me().unwrap();
    let progress = net.people[anna].get::<Calling>(me).unwrap().progress();
    assert!((0.2..0.6).contains(&progress), "{progress}");
    let seen = net.people[bruno].player(1).unwrap();
    assert!(net.people[bruno].get::<Calling>(seen).is_none());

    let on_a_horse = |net: &mut Network, person: usize| {
        let anna = net.people[person].player(1).unwrap();
        let riding = net.people[person].get::<Riding>(anna);
        riding.is_some_and(|riding| riding.animal == ItemId::Horse)
    };
    net.until("both see Anna on the horse", |net| {
        on_a_horse(net, anna) && on_a_horse(net, bruno)
    });

    net.people[anna].order(PlayerCommand::Mount);
    net.until("both see the horse on the ground", |net| {
        [anna, bruno]
            .into_iter()
            .all(|person| net.people[person].only::<Parked>().is_some() && !on_a_horse(net, person))
    });
    // Only its player knows where it waits.
    let me = net.people[anna].me().unwrap();
    net.until("Anna sees the circle", |net| {
        net.people[anna].get::<Near>(me) == Some(&Near(START))
    });
    let seen = net.people[bruno].player(1).unwrap();
    assert!(net.people[bruno].get::<Near>(seen).is_none());

    net.place(1, START + Vec2::Y * 9.0);
    net.until("the horse has gone", |net| {
        let is_gone = |person: &mut Person| person.only::<Parked>().is_none();
        net.people.iter_mut().all(is_gone) && net.people[anna].get::<Near>(me).is_none()
    });
}

#[test]
fn who_loses_the_connection_stops_calling() {
    let mut net = Network::new();
    let anna = net.join(1, START);
    net.join(2, START + Vec2::X * 3.0);
    // During a battle the character stays in the world for a while.
    net.battle();
    net.people[anna].order(PlayerCommand::Mount);
    net.until("the call starts", |net| {
        net.on_server::<Calling>(1).is_some()
    });
    let just_started = net.on_server::<Calling>(1).unwrap();
    net.people.remove(anna);
    net.until("the server notices", |net| {
        let is_lost = net.on_server::<Controller>(1) == Some(Controller(None));
        if !is_lost {
            // It may take longer than the horse to arrive.
            let player = find(&mut net.server, 1).unwrap();
            net.server
                .world_mut()
                .entity_mut(player)
                .insert(just_started);
        }
        is_lost
    });
    assert!(net.on_server::<Calling>(1).is_none());
    net.seconds(3.5);
    assert!(net.on_server::<Position>(1).is_some());
    assert!(net.on_server::<Riding>(1).is_none());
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
            spell: SpellId::RunicArrow,
            aim: Aim {
                point: ARENA.center,
                second_point: None,
                unit: Some(dragon),
            },
        });
        net.until("both see the wound", |net| {
            net.people.iter_mut().all(|person| health(person) < before)
        });
    }
    // Each screen knows the target by its own entity for that player.
    net.until("both see whom the dragon attacks", |net| {
        let dragon = only::<Dragon>(&mut net.server).unwrap();
        let target = net.server.world().get::<Prey>(dragon).unwrap().0;
        let Some(id) = [1, 2]
            .into_iter()
            .find(|&id| target.is_some() && find(&mut net.server, id) == target)
        else {
            return false;
        };
        net.people.iter_mut().all(|person| {
            let dragon = person.only::<Dragon>().unwrap();
            let target = person.player(id);
            target.is_some() && person.get::<Prey>(dragon) == Some(&Prey(target))
        })
    });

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
            && world
                .resource::<drago_client::items::chest::Chest>()
                .is_unlocked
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
            && net.on_server::<Held>(1) == Some(Held(Some(ItemId::RunicRecurve)))
    });
    let target = net.people[anna].player(2).unwrap();
    net.people[anna].order(PlayerCommand::Cast {
        spell: SpellId::RunicArrow,
        aim: Aim {
            point: START + Vec2::X * 5.0,
            second_point: None,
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

    net.people[bruno].order(PlayerCommand::ChooseSpell {
        place: Place::Equipped(Slot::Weapon),
        spell: SpellId::RunicSlice,
    });
    net.people[bruno].order(PlayerCommand::Cast {
        spell: SpellId::RunicSlice,
        aim: Aim {
            point: START,
            second_point: None,
            unit: None,
        },
    });
    net.until("the cooldown starts on Bruno's screen", |net| {
        let me = net.people[bruno].me().unwrap();
        !net.people[bruno]
            .get::<Cooldowns>(me)
            .unwrap()
            .is_ready(SpellId::RunicSlice)
    });
    // From here the clock runs on his computer.
    net.until("the cooldown ends", |net| {
        let me = net.people[bruno].me().unwrap();
        net.people[bruno]
            .get::<Cooldowns>(me)
            .unwrap()
            .is_ready(SpellId::RunicSlice)
    });
}

#[test]
fn a_second_login_takes_the_place_of_the_first() {
    let mut net = Network::new();
    let old = net.join(1, START);
    net.people[old].order(take_bow());
    net.until("the bow is in hand", |net| {
        net.on_server::<Inventory>(1).unwrap().weapon() == Some(ItemId::RunicRecurve)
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
    assert_eq!(mine.weapon(), Some(ItemId::RunicRecurve));
    net.people[new].order(PlayerCommand::MoveTo(START + Vec2::Y * 2.0));
    net.until("the new one is in command", |net| {
        net.on_server::<Position>(1).unwrap().0 != START
    });
}

/// The first two people are in the same party.
fn make_party(net: &mut Network) {
    let name = "giocatore 2".to_owned();
    net.people[0].ask(SocialCommand::Invite { name });
    net.until("the invitation is sent", |net| {
        net.people[0].heard("Hai invitato") == 1
    });
    net.people[1].ask(SocialCommand::Answer { accepts: true });
    net.until("both know the party", |net| {
        net.people[..2].iter_mut().all(|person| {
            let me = person.me().unwrap();
            person.get::<Party>(me).is_some()
        })
    });
}

#[test]
fn messages_reach_who_they_are_for() {
    let mut net = Network::new();
    let anna = net.join(1, START);
    let bruno = net.join(2, START + Vec2::X * 200.0);
    let carla = net.join(3, START + Vec2::Y * 2.0);
    let names: Vec<String> = (1..=3).map(|id| format!("Giocatore {id}")).collect();
    net.until("everybody knows who is there", |net| {
        let knows = |person: &network::Person| person.0.world().resource::<Roster>().0 == names;
        net.people.iter().all(knows)
    });

    // However far, everybody hears.
    net.people[anna].say(Channel::World, "ciao a tutti, perché no");
    net.until("the message is everywhere", |net| {
        let heard = |person: &network::Person| person.heard("perché no") == 1;
        net.people.iter().all(heard)
    });

    make_party(&mut net);
    net.people[bruno].say(Channel::Party, "solo per noi");
    net.until("Anna hears her party", |net| {
        net.people[anna].heard("solo per noi") == 1
    });
    // One's companions are known even if they cannot be seen.
    net.until("Anna knows where Bruno is", |net| {
        let near = net.people[anna].0.world().resource::<Companions>();
        near.0.len() == 1 && near.0[0].position == START + Vec2::X * 200.0
    });
    assert!(net.people[anna].player(2).is_none());
    net.seconds(0.5);
    assert_eq!(net.people[carla].heard("solo per noi"), 0);
    let world = net.people[carla].0.world();
    assert!(world.resource::<Companions>().0.is_empty());

    // Who is alone has nobody to talk to.
    net.people[carla].say(Channel::Party, "c'è qualcuno?");
    net.until("Carla is told", |net| {
        net.people[carla].heard("Non sei in un gruppo") == 1
    });
}

#[test]
fn messages_have_limits() {
    let mut net = Network::new();
    let anna = net.join(1, START);
    let bruno = net.join(2, START + Vec2::X * 3.0);
    net.people[anna].say(Channel::World, &"a".repeat(LONGEST_MESSAGE + 1));
    net.people[anna].say(Channel::World, "una riga\nfalsa");
    net.until("both are refused", |net| {
        net.people[anna].heard("Messaggio non valido") == 2
    });
    // Those counted too.
    for number in 0..6 {
        net.people[anna].say(Channel::World, &format!("numero {number}"));
    }
    net.until("Anna must wait", |net| {
        net.people[anna].heard("Troppi messaggi") > 0
    });
    net.seconds(0.5);
    assert_eq!(net.people[bruno].heard("numero"), MESSAGES - 2);
    assert_eq!(net.people[bruno].heard("aaa"), 0);
    assert_eq!(net.people[bruno].heard("falsa"), 0);
}

#[test]
fn two_hundred_names_arrive_whole() {
    let mut net = Network::new();
    net.join(1, START);
    // The longest names, with letters that take more space than the others.
    let names: Vec<String> = (0..200).map(|id| format!("èèèèèèèèèèèèè{id:03}")).collect();
    net.server.world_mut().write_message(ToClients {
        targets: SendTargets::CLIENTS_ONLY,
        message: Roster(names.clone()),
    });
    net.until("the list is whole", |net| {
        net.people[0].0.world().resource::<Roster>().0 == names
    });
}

#[test]
fn a_battle_hides_the_far_opponents() {
    let mut net = Network::new();
    for id in 1..=4 {
        net.join(id, START + Vec2::X * (id as f32 * 2.0));
    }
    net.battle();
    let teams: Vec<Team> = (1..=4)
        .map(|id| net.on_server::<Team>(id).unwrap())
        .collect();
    let mate = (1..4).find(|index| teams[*index] == teams[0]).unwrap();
    let foe = (1..4).find(|index| teams[*index] != teams[0]).unwrap();

    // Anna's companion takes a tower far from her: she knows, and sees the tower.
    let spot = ISLAND.towers[1] + Vec2::new(3.0, 0.0);
    net.place(mate as u64 + 1, spot);
    net.until("Anna follows her companion", |net| {
        let world = net.people[0].0.world();
        let near = world.resource::<Companions>();
        world.resource::<Battle>().towers[1].hold != 0.0
            && near.0.len() == 1
            && near.0[0].position == spot
    });
    let names: Vec<String> = net.people[0]
        .0
        .world()
        .resource::<Standings>()
        .0
        .iter()
        .map(|line| line.name.clone())
        .collect();
    assert_eq!(names.len(), 4, "{names:?}");

    // Of the opponents she only has the name.
    assert!(net.people[0].player(foe as u64 + 1).is_none());
    let opponent = format!("Giocatore {}", foe + 1);
    let world = net.people[0].0.world();
    let near = &world.resource::<Companions>().0;
    assert!(near.iter().all(|companion| companion.name != opponent));

    // Two leave: nobody is left in their team.
    for index in (0..4).filter(|index| teams[*index] == teams[foe]) {
        net.people[index].ask(SocialCommand::LeaveBattle);
    }
    net.until("Anna's team wins", |net| {
        let battle = net.people[0].0.world().resource::<Battle>();
        battle.phase == Phase::Over(Some(teams[0]))
    });
    let home = START + Vec2::X * ((foe as f32 + 1.0) * 2.0);
    assert_eq!(net.on_server::<Position>(foe as u64 + 1).unwrap().0, home);
}

#[test]
fn a_spell_that_hits_nobody_does_not_hold_back() {
    let mut net = Network::new();
    let anna = net.join(1, START);
    net.people[anna].order(PlayerCommand::ChooseSpell {
        place: Place::Equipped(Slot::Weapon),
        spell: SpellId::RunicSlice,
    });
    net.people[anna].order(PlayerCommand::Cast {
        spell: SpellId::RunicSlice,
        aim: Aim {
            point: START + Vec2::X,
            second_point: None,
            unit: None,
        },
    });
    net.until("the spell is cast", |net| {
        let cooldowns = net.on_server::<Cooldowns>(1).unwrap();
        !cooldowns.is_ready(SpellId::RunicSlice)
    });
    net.people.clear();
    let wait = net.until("Anna is gone", |net| find(&mut net.server, 1).is_none());
    // Not the twenty seconds of who runs away.
    assert!(wait < Duration::from_secs(15), "{wait:?}");
}

#[test]
fn there_is_time_to_come_back_to_a_battle() {
    let mut net = Network::new();
    net.join(1, START);
    let bruno = net.join(2, START + Vec2::X * 2.0);
    net.battle();
    let team = net.on_server::<Team>(1).unwrap();
    net.people.remove(0);
    let bruno = bruno - 1;
    net.until("the server notices", |net| {
        net.on_server::<Controller>(1) == Some(Controller(None))
    });
    let anna = net.join(1, START);
    assert_eq!(net.on_server::<Team>(1), Some(team));
    assert!(is_in_the_sky(net.on_server::<Position>(1).unwrap().0));
    // The news about the battle come a moment after her character.
    net.until("Anna sees the battle again", |net| {
        let battle = net.people[anna].0.world().resource::<Battle>();
        battle.phase == Phase::Fighting
    });

    // This time she does not.
    net.people.remove(anna);
    let wait = net.until("Anna is out", |net| find(&mut net.server, 1).is_none());
    assert!(wait > Duration::from_secs(19), "{wait:?}");
    net.until("Bruno wins", |net| {
        let battle = net.people[bruno].0.world().resource::<Battle>();
        battle.phase == Phase::Over(Some(team.other()))
    });
}

#[test]
fn who_is_not_fighting_leaves_at_once() {
    let mut net = Network::new();
    net.join(1, START);
    let bruno = net.join(2, START + Vec2::X);
    // Waiting for a battle is not fighting.
    net.people[0].ask(SocialCommand::JoinBattle);
    net.until("Anna is in the queue", |net| {
        net.on_server::<drago_client::battle::Queued>(1).is_some()
    });
    net.people.remove(0);
    net.until("Anna is gone", |net| find(&mut net.server, 1).is_none());
    net.until("Bruno is alone", |net| {
        net.people[bruno - 1].player(1).is_none()
    });
}

#[test]
fn who_goes_back_to_the_menu_says_goodbye() {
    let mut net = Network::new();
    let anna = net.join(1, START);
    net.join(2, START + Vec2::X);
    net.people[anna].0.world_mut().write_message(LeaveGame);
    let wait = net.until("Anna is gone", |net| find(&mut net.server, 1).is_none());
    // Without a goodbye the server waits much longer before giving up.
    assert!(wait < Duration::from_secs(3), "{wait:?}");
    net.until("back to the menu", |net| state(net, anna) == AppState::Menu);
    let person = &mut net.people[anna];
    // It was not a problem.
    let problem = person.0.world().resource::<ConnectionProblem>();
    assert_eq!(problem.0, None);
    assert!(person.player(1).is_none() && person.player(2).is_none());

    // And the way is free, alone or with others again.
    person
        .0
        .world_mut()
        .resource_mut::<NextState<AppState>>()
        .set(AppState::Playing);
    net.seconds(0.2);
    assert!(net.people[anna].me().is_some());
    assert!(net.people[anna].only::<Dragon>().is_some());
    net.people[anna].0.world_mut().write_message(LeaveGame);
    net.until("alone it is at once", |net| {
        state(net, anna) == AppState::Menu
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
