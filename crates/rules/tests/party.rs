//! Several players in the same world, and orders that cannot be trusted.

mod common;

use bevy::prelude::*;
use common::{ARENA, Game, START};
use drago_rules::{
    actors::{
        ActorKind, Position,
        dragon::{DragonPhase, DragonState},
        player::{Order, PlayerCommand},
    },
    combat::{
        cast::{Aim, Casting, Cooldowns},
        damage::{Dead, Health},
        fight::InCombat,
        spells::{SpellId, StatusId},
    },
    config::{INVITATION_TIME, PARTY_SIZE, SCALES},
    items::{
        catalog::{ItemId, NpcId, Slot},
        chest::{AtChest, Chest},
        drops::GroundItem,
        inventory::{Held, Inventory, Item, Place},
    },
    social::{Party, SocialCommand},
    world::{
        chunks::ActiveChunks,
        grid::{Camp, Map},
    },
};

const HAND: Place = Place::Equipped(Slot::Weapon);

#[test]
fn everyone_obeys_only_their_own_person() {
    let mut game = Game::new();
    let host = game.player();
    let guest = game.guest(7, START + Vec2::Y * 5.0);
    game.steps(2);

    game.command_from(guest, PlayerCommand::MoveTo(START + Vec2::new(6.0, 5.0)));
    game.command_from(
        guest,
        PlayerCommand::MoveItem {
            from: Place::Bag(0),
            to: HAND,
        },
    );
    game.seconds(3.0);
    assert_eq!(game.get::<Position>(host).0, START);
    assert_eq!(game.weapon(host), Some(ItemId::Sword));
    let goal = START + Vec2::new(6.0, 5.0);
    assert!(game.get::<Position>(guest).0.distance(goal) < 0.3);
    assert_eq!(game.weapon(guest), Some(ItemId::Bow));
    assert_eq!(game.get::<Held>(guest), Held(Some(ItemId::Bow)));
}

#[test]
fn everyone_has_their_own_enemy_and_their_own_queue() {
    let mut game = Game::new();
    let host = game.player();
    let far = START + Vec2::Y * 30.0;
    let guest = game.guest(7, far);
    let first = game.dummy(ActorKind::Goblin, START + Vec2::X * 4.0);
    let second = game.dummy(ActorKind::Goblin, far + Vec2::X * 4.0);
    for enemy in [first, second] {
        game.set(enemy, Health::full(5000.0));
    }
    game.command_from(host, PlayerCommand::Attack(first));
    game.command_from(guest, PlayerCommand::Attack(second));
    game.seconds(4.0);
    assert_eq!(game.get::<Order>(host), Order::Attack(first));
    assert_eq!(game.get::<Order>(guest), Order::Attack(second));
    assert!(game.health(first) < 5000.0 && game.health(second) < 5000.0);

    // One walks away after another spell, the other one goes on.
    game.command_from(guest, PlayerCommand::Stop);
    game.steps(2);
    game.cast(guest, SpellId::FireBreath, far + Vec2::X, None);
    game.steps(3);
    let goal = far + Vec2::new(0.0, 5.0);
    game.command_from(guest, PlayerCommand::KeepMoving(goal));
    game.steps(3);
    assert!(game.has::<Casting>(guest), "holding the button waits");
    game.seconds(4.0);
    assert!(game.get::<Position>(guest).0.distance(goal) < 0.4);
    assert_eq!(game.get::<Order>(host), Order::Attack(first));
    assert!(game.get::<Position>(host).0.distance(START) < 4.0);
}

#[test]
fn the_world_is_awake_around_every_player() {
    let mut game = Game::new();
    let far = START + Vec2::splat(150.0);
    let guest = game.guest(7, far);
    game.steps(2);
    let active = game.resource::<ActiveChunks>();
    assert!(active.contains(START) && active.contains(far));
    assert!(!active.contains(START + Vec2::splat(75.0)));

    game.app.world_mut().despawn(guest);
    game.steps(2);
    let active = game.resource::<ActiveChunks>();
    assert!(active.contains(START) && !active.contains(far));
}

#[test]
fn an_item_goes_to_one_player_only() {
    let mut game = Game::new();
    let host = game.player();
    let guest = game.guest(7, START + Vec2::X);
    let chest = Chest::default();
    let item = game
        .app
        .world_mut()
        .spawn((GroundItem(Item::new(ItemId::PlateHelmet)), Position(START)))
        .id();
    game.command(PlayerCommand::PickUp(item));
    game.steps(1);
    game.command_from(guest, PlayerCommand::PickUp(item));
    game.steps(3);
    let owners =
        [host, guest].map(|player| game.inventory(player).get(Place::Bag(2), &chest).is_some());
    assert_eq!(owners.iter().filter(|has| **has).count(), 1, "{owners:?}");
    assert!(game.app.world().get_entity(item).is_err());
}

#[test]
fn the_same_chest_item_is_taken_once() {
    let mut game = Game::new();
    let host = game.player();
    let guest = game.guest(7, ARENA.chest - Vec2::X);
    let late = game.guest(8, ARENA.chest - Vec2::X * 8.0);
    game.place(host, ARENA.chest - Vec2::X * 1.2);
    game.steps(2);
    let dragon = game.dragon();
    game.set_health(dragon, 0.0);
    game.seconds(2.0);
    for player in [host, guest] {
        game.command_from(player, PlayerCommand::OpenChest);
    }
    game.steps(3);
    assert!(game.has::<AtChest>(host) && game.has::<AtChest>(guest));

    let take = PlayerCommand::MoveItem {
        from: Place::Chest(0),
        to: Place::Bag(9),
    };
    // Who is not at the chest gets nothing, even if quicker.
    for player in [late, guest, host] {
        game.command_from(player, take);
    }
    game.steps(3);
    let chest = game.resource::<Chest>().clone();
    let mut owned = |player| game.inventory(player).get(Place::Bag(9), &chest);
    assert_eq!(owned(late), None);
    // The whole pile: a victory is one spear, for one person.
    let scales = Item::stack(ItemId::DragonScale, SCALES);
    assert_eq!(owned(guest), Some(scales));
    assert_eq!(owned(host), None);
    assert_eq!(chest.items[0], None);
}

#[test]
fn the_dragon_goes_on_while_someone_fights() {
    let mut game = Game::new();
    let host = game.player();
    let guest = game.guest(7, ARENA.center - Vec2::X * 4.0);
    game.place(host, ARENA.center + Vec2::X * 4.0);
    let dragon = game.dragon();
    game.steps(3);
    game.set_health(dragon, 6000.0);

    // One dies, the other one keeps the fight going.
    game.set_health(host, 0.0);
    game.set_health(guest, 1e9);
    game.steps(5);
    assert!(game.has::<Dead>(host));
    assert_eq!(game.health(dragon), 6000.0);
    assert_eq!(game.resource::<DragonState>().phase, DragonPhase::Alive);

    game.app.world_mut().despawn(guest);
    game.steps(3);
    assert_eq!(game.get::<Health>(dragon).fraction(), 1.0);
}

#[test]
fn enemies_choose_the_nearest_living_player() {
    let camp = START + Vec2::X * 6.0;
    let mut map = Map::open(START, ARENA);
    map.camps.push(Camp {
        position: camp,
        members: vec![ActorKind::Goblin],
    });
    let mut game = Game::on(map);
    let host = game.player();
    let near = game.guest(7, camp - Vec2::X * 2.0);
    let full = |game: &Game, player| game.get::<Health>(player).fraction() == 1.0;
    game.seconds(3.0);
    assert!(!full(&game, near) && full(&game, host));

    game.set_health(near, 0.0);
    game.steps(3);
    game.place(host, camp + Vec2::X * 3.0);
    game.seconds(2.5);
    assert!(!full(&game, host));
}

#[test]
fn players_fight_each_other() {
    let mut game = Game::new();
    let host = game.player();
    let guest = game.guest(7, START + Vec2::X);
    game.steps(2);
    let full = game.health(host);

    // In an area, and as the chosen target.
    game.cast(host, SpellId::Slash, START + Vec2::X, None);
    game.seconds(1.0);
    let wounded = game.health(guest);
    assert!(wounded < full);
    assert_eq!(game.health(host), full, "nobody hurts themselves");
    game.cast(host, SpellId::StunningBlow, START, Some(guest));
    game.seconds(1.0);
    assert!(game.health(guest) < wounded);
    assert!(game.has_status(guest, StatusId::Stunned.def()));

    // Who dies comes back at the start with the same items.
    game.place(guest, START + Vec2::Y * 2.0);
    game.set_health(guest, 1.0);
    game.cast(host, SpellId::Earthquake, START, None);
    game.seconds(1.0);
    assert!(game.has::<Dead>(guest));
    game.place(host, START + Vec2::X * 20.0);
    game.seconds(3.5);
    assert!(!game.has::<Dead>(guest));
    assert_eq!(game.get::<Position>(guest).0, START);
    assert_eq!(game.weapon(guest), Some(ItemId::Sword));
}

#[test]
fn healing_is_only_for_oneself() {
    let mut game = Game::new();
    let host = game.player();
    let guest = game.guest(7, START + Vec2::X);
    game.steps(2);
    for player in [host, guest] {
        game.set_health(player, 500.0);
        // In peace health would come back by itself.
        game.set(player, InCombat::default());
    }
    game.cast(host, SpellId::HolyTouch, START, Some(guest));
    game.seconds(1.0);
    assert_eq!(game.health(guest), 500.0);

    game.cast(host, SpellId::HolyCircle, START, None);
    game.seconds(6.0);
    assert!(game.health(host) > 500.0);
    assert_eq!(game.health(guest), 500.0);
}

fn invite(game: &mut Game, host: Entity, id: u64) {
    // Capital letters do not matter.
    let name = format!("ospite {id}");
    game.ask(host, SocialCommand::Invite { name });
    game.steps(2);
}

fn accept(game: &mut Game, guest: Entity) {
    game.ask(guest, SocialCommand::Answer { accepts: true });
}

fn party(game: &Game, player: Entity) -> Option<Party> {
    game.has::<Party>(player).then(|| game.get::<Party>(player))
}

#[test]
fn a_party_helps_and_does_not_hurt() {
    let mut game = Game::new();
    let host = game.guest(1, START);
    let friend = game.guest(2, START + Vec2::X);
    let stranger = game.guest(3, START - Vec2::X);
    game.steps(2);
    invite(&mut game, host, 2);
    assert_eq!(party(&game, friend), None, "not without an answer");
    accept(&mut game, friend);
    game.steps(2);
    assert!(party(&game, host).is_some());
    assert_eq!(party(&game, host), party(&game, friend));
    assert_eq!(party(&game, stranger), None);

    for player in [friend, stranger] {
        game.set_health(player, 500.0);
        game.set(player, InCombat::default());
    }
    game.cast(host, SpellId::Earthquake, START, None);
    game.seconds(1.0);
    assert_eq!(game.health(friend), 500.0);
    let wounded = game.health(stranger);
    assert!(wounded < 500.0);

    // Not even when a friend is the chosen target.
    game.cast(host, SpellId::StunningBlow, START, Some(friend));
    game.seconds(1.0);
    assert_eq!(game.health(friend), 500.0);
    assert!(!game.has_status(friend, StatusId::Stunned.def()));

    game.cast(host, SpellId::HolyCircle, START, None);
    game.seconds(3.0);
    assert!(game.health(friend) > 500.0);
    assert_eq!(game.health(stranger), wounded);
}

#[test]
fn a_full_party_takes_nobody_else() {
    let mut game = Game::new();
    let host = game.guest(1, START);
    let guests: Vec<Entity> = (2..=6)
        .map(|id| game.guest(id, START + Vec2::Y * id as f32 * 2.0))
        .collect();
    game.steps(2);
    for id in 2..=6 {
        invite(&mut game, host, id);
    }
    // All in the same step: one is too many.
    for guest in &guests {
        accept(&mut game, *guest);
    }
    game.steps(2);
    let inside = guests
        .iter()
        .filter(|guest| party(&game, **guest).is_some())
        .count();
    assert_eq!(inside + 1, PARTY_SIZE);
}

#[test]
fn invitations_expire() {
    let mut game = Game::new();
    let host = game.guest(1, START);
    let guest = game.guest(2, START + Vec2::X * 3.0);
    game.steps(2);
    accept(&mut game, guest);
    game.steps(2);
    assert_eq!(party(&game, guest), None, "nobody asked");

    invite(&mut game, host, 2);
    game.seconds(f64::from(INVITATION_TIME) + 0.1);
    accept(&mut game, guest);
    game.steps(2);
    assert_eq!(party(&game, guest), None);

    invite(&mut game, host, 2);
    game.ask(guest, SocialCommand::Answer { accepts: false });
    game.steps(2);
    accept(&mut game, guest);
    game.steps(2);
    assert_eq!(party(&game, guest), None, "already refused");

    invite(&mut game, host, 2);
    game.seconds(f64::from(INVITATION_TIME) - 1.0);
    accept(&mut game, guest);
    game.steps(2);
    assert!(party(&game, guest).is_some());
}

#[test]
fn nobody_is_a_party_alone() {
    let mut game = Game::new();
    let people: Vec<Entity> = (1..=3)
        .map(|id| game.guest(id, START + Vec2::Y * id as f32 * 2.0))
        .collect();
    game.steps(2);
    for (id, guest) in [(2, people[1]), (3, people[2])] {
        invite(&mut game, people[0], id);
        accept(&mut game, guest);
        game.steps(2);
    }
    let first = party(&game, people[0]);
    assert!(first.is_some());

    // Who made the party is not special.
    game.ask(people[0], SocialCommand::LeaveParty);
    game.steps(3);
    assert_eq!(party(&game, people[0]), None);
    assert_eq!([1, 2].map(|index| party(&game, people[index])), [first; 2]);

    // Leaving the world is leaving the party.
    game.app.world_mut().despawn(people[2]);
    game.steps(3);
    assert_eq!(party(&game, people[1]), None);
}

#[test]
fn impossible_orders_are_ignored() {
    let mut game = Game::new();
    let player = game.player();
    let cast = |spell, point| PlayerCommand::Cast {
        spell,
        aim: Aim {
            point,
            second_point: None,
            unit: None,
        },
    };
    let gone = game.app.world_mut().spawn_empty().id();
    game.app.world_mut().despawn(gone);
    game.command(PlayerCommand::MoveTo(Vec2::NAN));
    game.command(PlayerCommand::KeepMoving(Vec2::splat(f32::NEG_INFINITY)));
    game.command(PlayerCommand::Attack(gone));
    game.command(PlayerCommand::Attack(player));
    game.command(cast(SpellId::Cleave, Vec2::splat(f32::INFINITY)));
    // The sword does not give this spell.
    game.command(cast(SpellId::FireBreath, START + Vec2::X));
    game.command(PlayerCommand::MoveItem {
        from: Place::Bag(usize::MAX),
        to: Place::Chest(usize::MAX),
    });
    game.command(PlayerCommand::MoveItem {
        from: HAND,
        to: Place::Bag(usize::MAX),
    });
    game.command(PlayerCommand::ChooseSpell {
        place: Place::Bag(usize::MAX),
        spell: SpellId::FireBreath,
    });
    game.command(PlayerCommand::PickUp(player));
    game.seconds(0.5);

    // There is no city here, nor anything to gather.
    let before = game.get::<Inventory>(player);
    game.command(PlayerCommand::Talk(NpcId::FreeCrafter));
    game.command(PlayerCommand::Craft(ItemId::Axe));
    game.command(PlayerCommand::Discard {
        place: Place::Bag(usize::MAX),
        item: ItemId::Bow,
    });
    for at in [IVec2::MAX, IVec2::MIN, IVec2::NEG_ONE, IVec2::splat(100)] {
        game.command(PlayerCommand::Gather(at));
    }
    game.seconds(0.5);
    assert_eq!(game.get::<Inventory>(player), before);
    assert_eq!(game.get::<Position>(player).0, START);
    assert_eq!(game.get::<Order>(player), Order::None);
    assert!(!game.has::<Casting>(player));
    let cooldowns = game.get::<Cooldowns>(player);
    assert!(cooldowns.is_ready(SpellId::Cleave) && cooldowns.is_ready(SpellId::FireBreath));
    assert_eq!(game.weapon(player), Some(ItemId::Sword));
}

#[test]
fn the_dead_can_only_look_at_their_items() {
    let mut game = Game::new();
    let player = game.player();
    game.set_health(player, 0.0);
    game.steps(3);
    game.command(PlayerCommand::MoveTo(START + Vec2::X * 5.0));
    game.command(PlayerCommand::MoveItem {
        from: Place::Bag(0),
        to: HAND,
    });
    game.seconds(1.0);
    assert!(game.has::<Dead>(player));
    assert_eq!(game.get::<Position>(player).0, START);
    assert_eq!(game.weapon(player), Some(ItemId::Bow));
}
