//! The state of who is fighting, and the health that comes back in peace.

mod common;

use bevy::prelude::*;
use common::{Game, START};
use drago_rules::{
    actors::{ActorKind, player::PlayerCommand},
    combat::{
        damage::{Dead, Health, Shielded},
        fight::InCombat,
        spells::SpellId,
    },
    config::COMBAT_TIME,
    items::{
        catalog::{ItemId, Slot},
        chest::Chest,
        inventory::Place,
    },
};

const HAND: Place = Place::Equipped(Slot::Weapon);

#[test]
fn a_blow_puts_both_players_in_combat() {
    let mut game = Game::new();
    let host = game.player();
    let near = game.guest(7, START + Vec2::X);
    let far = game.guest(8, START + Vec2::X * 9.0);
    game.steps(2);
    assert!(!game.has::<InCombat>(host));
    game.cast(host, SpellId::Slash, START + Vec2::X, None);
    game.seconds(1.0);
    assert!(game.has::<InCombat>(host) && game.has::<InCombat>(near));
    assert!(!game.has::<InCombat>(far));

    game.seconds(f64::from(COMBAT_TIME) - 1.5);
    assert!(game.has::<InCombat>(host));
    game.seconds(1.5);
    assert!(!game.has::<InCombat>(host) && !game.has::<InCombat>(near));
}

#[test]
fn every_blow_starts_the_wait_again() {
    let mut game = Game::new();
    let host = game.player();
    game.guest(7, START + Vec2::X);
    game.steps(2);
    let left = |game: &Game| game.get::<InCombat>(host).remaining();
    game.cast(host, SpellId::Slash, START + Vec2::X, None);
    game.seconds(6.0);
    assert!(left(&game) < COMBAT_TIME - 5.0, "{}", left(&game));
    game.cast(host, SpellId::Slash, START + Vec2::X, None);
    game.seconds(1.0);
    assert!(left(&game) > COMBAT_TIME - 1.0, "{}", left(&game));
}

#[test]
fn enemies_put_a_player_in_combat_too() {
    let mut game = Game::new();
    let host = game.player();
    let goblin = game.dummy(ActorKind::Goblin, START + Vec2::X);
    game.cast(goblin, SpellId::Slash, START, None);
    game.seconds(1.0);
    assert!(game.has::<InCombat>(host));
    // The state is for players: enemies already heal when they go home.
    assert!(!game.has::<InCombat>(goblin));

    let other = game.guest(7, START + Vec2::Y * 9.0);
    let archer = game.dummy(ActorKind::Archer, START + Vec2::new(1.0, 9.0));
    game.steps(2);
    game.cast(other, SpellId::Slash, START + Vec2::new(1.0, 9.0), None);
    game.seconds(1.0);
    assert!(game.get::<Health>(archer).fraction() < 1.0);
    assert!(game.has::<InCombat>(other));
}

#[test]
fn spells_that_hurt_nobody_are_not_a_fight() {
    let mut game = Game::new();
    let host = game.player();
    game.set_health(host, 500.0);
    game.cast(host, SpellId::Heal, START, Some(host));
    game.seconds(1.0);
    game.cast(host, SpellId::Slash, START + Vec2::X, None);
    game.seconds(1.0);
    assert!(!game.has::<InCombat>(host), "nobody was there");

    let dummy = game.dummy(ActorKind::Goblin, START + Vec2::X);
    game.set(dummy, Shielded);
    game.cast(host, SpellId::Whirlwind, START, None);
    game.seconds(1.0);
    assert!(!game.has::<InCombat>(host), "the target was protected");
}

#[test]
fn spells_and_equipment_cannot_change_in_combat() {
    let mut game = Game::new();
    let host = game.player();
    let guest = game.guest(7, START + Vec2::X);
    game.steps(2);
    game.cast(guest, SpellId::Slash, START, None);
    game.seconds(1.0);
    assert!(game.has::<InCombat>(host));

    let helmet = Place::Equipped(Slot::Helmet);
    let choose = PlayerCommand::ChooseSpell {
        place: helmet,
        choice: 1,
    };
    let wear = PlayerCommand::MoveItem {
        from: Place::Bag(0),
        to: HAND,
    };
    let undress = PlayerCommand::MoveItem {
        from: HAND,
        to: Place::Bag(9),
    };
    let tidy = PlayerCommand::MoveItem {
        from: Place::Bag(1),
        to: Place::Bag(5),
    };
    let chest = Chest::default();
    for command in [choose, wear, undress, tidy] {
        game.command(command);
    }
    game.steps(3);
    assert_eq!(game.weapon(host), Some(ItemId::Sword));
    let choice = |game: &mut Game| {
        let helmet = game.inventory(host).get(helmet, &chest).unwrap();
        helmet.choice()
    };
    assert_eq!(choice(&mut game), 0);
    // The bag can always be put in order.
    assert!(game.inventory(host).get(Place::Bag(5), &chest).is_some());

    game.seconds(f64::from(COMBAT_TIME));
    for command in [choose, wear] {
        game.command(command);
    }
    game.steps(3);
    assert_eq!(game.weapon(host), Some(ItemId::Bow));
    assert_eq!(choice(&mut game), 1);
}

#[test]
fn health_comes_back_only_in_peace() {
    let mut game = Game::new();
    let host = game.player();
    let guest = game.guest(7, START + Vec2::X);
    game.steps(2);
    let max = game.get::<Health>(host).max;
    game.cast(guest, SpellId::Slash, START, None);
    game.seconds(1.0);
    game.set_health(host, max / 2.0);
    game.seconds(5.0);
    assert_eq!(game.health(host), max / 2.0);

    game.seconds(5.0);
    assert!(!game.has::<InCombat>(host));
    let before = game.health(host);
    game.seconds(5.0);
    let gained = (game.health(host) - before) / max;
    assert!((gained - 0.15).abs() < 0.001, "{gained}");

    // Never beyond the maximum.
    game.set_health(host, max - 1.0);
    game.seconds(2.0);
    assert_eq!(game.health(host), max);
}

#[test]
fn death_ends_the_fight() {
    let mut game = Game::new();
    let host = game.player();
    let guest = game.guest(7, START + Vec2::X);
    game.steps(2);
    game.set_health(host, 1.0);
    game.cast(guest, SpellId::Slash, START, None);
    game.seconds(1.0);
    assert!(game.has::<Dead>(host));
    assert!(!game.has::<InCombat>(host));
    assert_eq!(game.health(host), 0.0, "the dead do not recover");
}
