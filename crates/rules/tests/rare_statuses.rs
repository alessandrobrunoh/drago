//! What a status can do although no spell gives it now: who cannot be touched,
//! and the stacks that each author keeps for themselves.

mod common;

use bevy::prelude::*;
use common::{Game, START};
use drago_rules::{
    actors::{ActorKind, Position, player::PlayerCommand},
    combat::{
        cast::Cooldowns,
        damage::Health,
        definition::{Dose, EffectKind, StatusDef},
        shove::Shove,
        spells::{SpellId, StatusId},
        status::{Given, Statuses},
    },
    social::Party,
};

static ICE: StatusDef = StatusDef {
    name: "Ghiaccio di prova",
    duration: 3.0,
    taken: 0.0,
    untouchable: true,
    ..*StatusId::Hardened.def()
};

static SHARED: StatusDef = StatusDef {
    name: "Pila di prova",
    duration: 1.0,
    taken: -0.1,
    max_stacks: 3,
    stacks_apart: true,
    ..*StatusId::Hardened.def()
};

/// A character of the players' own party, without a will of its own.
fn ally(game: &mut Game, position: Vec2) -> Entity {
    let ally = game.dummy(ActorKind::Player, position);
    game.set(ally, Party(1));
    game.steps(1);
    ally
}

/// A goblin that nothing here can kill.
fn goblin(game: &mut Game, position: Vec2) -> Entity {
    let goblin = game.dummy(ActorKind::Goblin, position);
    game.steps(1);
    game.set(goblin, Health::full(10_000.0));
    goblin
}

fn level(game: &Game, who: Entity, status: &StatusDef) -> u8 {
    game.get::<Statuses>(who).level_of(status)
}

#[test]
fn nothing_hurts_heals_or_holds_the_untouchable() {
    let mut game = Game::new();
    let frozen = ally(&mut game, START);
    let friend = ally(&mut game, START + Vec2::X * 2.0);
    let enemy = goblin(&mut game, START + Vec2::Y * 3.0);
    let health = game.full_health(frozen) - 30.0;
    game.set_health(frozen, health);
    assert_eq!(game.apply(frozen, &ICE), Given::Added);

    game.hit(enemy, SpellId::Slash, &[frozen], 40.0);
    assert_eq!(game.health(frozen), health);
    game.affect(friend, frozen, EffectKind::Heal(20.0));
    assert_eq!(game.health(frozen), health);
    for status in [StatusId::Stunned, StatusId::Blessed, StatusId::Burning] {
        assert_eq!(game.apply(frozen, status.def()), Given::Refused);
    }
    game.affect(enemy, frozen, EffectKind::Pull(2.0));
    game.steps(5);
    assert!(!game.has::<Shove>(frozen));
    assert_eq!(game.get::<Position>(frozen).0, START);
}

#[test]
fn what_already_burned_does_nothing_to_the_untouchable() {
    let mut game = Game::new();
    let player = game.player();
    let enemy = goblin(&mut game, START + Vec2::X * 2.0);
    game.give(enemy, player, Dose::new(StatusId::Burning.def()), 1);
    game.seconds(1.1);
    assert!(game.health(enemy) < game.full_health(enemy));

    game.apply(enemy, &ICE);
    let health = game.health(enemy);
    game.seconds(2.0);
    assert!(game.health(enemy) >= health);
}

#[test]
fn the_untouchable_takes_no_orders_until_it_ends() {
    let mut game = Game::new();
    let player = game.player();
    let at = game.get::<Position>(player).0;
    game.apply(player, &ICE);
    game.command(PlayerCommand::MoveTo(START + Vec2::X * 5.0));
    game.cast(player, SpellId::Rush, START, None);
    game.seconds(1.0);
    assert_eq!(game.get::<Position>(player).0, at);
    assert!(game.get::<Cooldowns>(player).is_ready(SpellId::Rush));

    game.seconds(2.2);
    assert!(!game.has_status(player, &ICE));
    // The order given in the meantime was not kept for later.
    assert_eq!(game.get::<Position>(player).0, at);
    game.command(PlayerCommand::MoveTo(START + Vec2::X * 5.0));
    game.seconds(1.0);
    assert!(game.get::<Position>(player).0.x > START.x + 1.0);
}

#[test]
fn each_author_holds_one_stack_and_the_last_finds_no_place() {
    let mut game = Game::new();
    let friend = ally(&mut game, START);
    let authors =
        [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y].map(|side| ally(&mut game, START + side * 2.0));
    let [first, .., last] = authors;
    let stack = Dose::new(&SHARED);
    for author in &authors[..3] {
        assert_eq!(game.give(friend, *author, stack, 1), Given::Added);
    }
    assert_eq!(game.give(friend, last, stack, 1), Given::Refused);
    // Another cast of the same author does not count twice.
    assert_eq!(game.give(friend, first, stack, 2), Given::Renewed);
    assert_eq!(level(&game, friend, &SHARED), 3);
}

#[test]
fn a_stack_goes_away_when_its_author_stops_giving_it() {
    let mut game = Game::new();
    let friend = ally(&mut game, START);
    let first = ally(&mut game, START + Vec2::X * 2.0);
    let second = ally(&mut game, START - Vec2::X * 2.0);
    let stack = Dose::new(&SHARED);
    for author in [first, second] {
        assert_eq!(game.give(friend, author, stack, 1), Given::Added);
    }
    game.seconds(0.6);
    assert_eq!(game.give(friend, second, stack, 2), Given::Renewed);
    game.seconds(0.6);
    assert_eq!(level(&game, friend, &SHARED), 1);
    game.seconds(0.6);
    assert_eq!(level(&game, friend, &SHARED), 0);
}
