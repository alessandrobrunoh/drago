//! Falling and dying: who is knocked out, who finishes them, and what is lost.

mod common;

use bevy::prelude::*;
use common::{Game, START};
use drago_rules::{
    actors::{
        ActorKind,
        player::{Executing, PlayerCommand},
    },
    combat::{damage::Dead, knocked_out::KnockedOut, recap::DamageRecap, spells::SpellId},
    config::{FINISH_TIME, KO_PVP_TIME, KO_TIME, REVIVE_HEALTH},
    items::{
        durability::FULL,
        inventory::{Item, Place},
        sack::Sack,
    },
};

/// A monster without a will of its own, to deal the blows.
fn monster(game: &mut Game) -> Entity {
    game.dummy(ActorKind::Goblin, START - Vec2::X)
}

/// What a player has, without the wear of the blows taken.
fn carried(game: &mut Game, player: Entity) -> Vec<(Place, Item)> {
    let whole = |(place, mut item): (Place, Item)| {
        item.durability = FULL;
        (place, item)
    };
    game.inventory(player).items().map(whole).collect()
}

fn sacks(game: &mut Game) -> usize {
    let world = game.app.world_mut();
    world.query::<&Sack>().iter(world).count()
}

fn left(game: &Game, player: Entity) -> f32 {
    game.get::<KnockedOut>(player).left
}

/// A monster takes the last health of a player.
fn knock_out(game: &mut Game, player: Entity) {
    let goblin = monster(game);
    game.steps(1);
    game.hit(goblin, SpellId::Slash, &[player], 100_000.0);
    game.steps(2);
    assert!(game.has::<Dead>(player) && game.has::<KnockedOut>(player));
}

/// The host is knocked out by a monster, with another player next to them.
fn with_a_rival() -> (Game, Entity, Entity) {
    let mut game = Game::new();
    let host = game.player();
    let rival = game.guest(7, START + Vec2::X);
    game.steps(2);
    knock_out(&mut game, host);
    (game, host, rival)
}

#[test]
fn giving_up_only_works_during_ko_and_drops_items_once() {
    let mut game = Game::new();
    let player = game.player();
    game.command(PlayerCommand::GiveUp);
    game.steps(2);
    assert!(!game.has::<Dead>(player));
    knock_out(&mut game, player);
    game.command(PlayerCommand::GiveUp);
    game.command(PlayerCommand::GiveUp);
    game.steps(3);
    assert!(game.has::<Dead>(player));
    assert!(!game.has::<KnockedOut>(player));
    assert_eq!(sacks(&mut game), 1);
    assert!(carried(&mut game, player).is_empty());
}

#[test]
fn a_monster_only_knocks_out_and_nothing_is_lost() {
    let mut game = Game::new();
    let player = game.player();
    let before = carried(&mut game, player);
    knock_out(&mut game, player);
    assert!((left(&game, player) - KO_TIME).abs() < 1.0);
    assert!(game.get::<DamageRecap>(player).killer().is_some());
    assert_eq!(carried(&mut game, player), before);

    // Nobody asks to be born again from the ground.
    game.command(PlayerCommand::Respawn);
    game.seconds(5.0);
    assert!(game.has::<KnockedOut>(player));

    game.seconds(f64::from(KO_TIME) - 4.5);
    assert!(!game.has::<Dead>(player) && !game.has::<KnockedOut>(player));
    let share = game.health(player) / game.full_health(player);
    assert!((share - REVIVE_HEALTH).abs() < 0.05, "{share}");
    assert_eq!(carried(&mut game, player), before);
    assert_eq!(sacks(&mut game), 0);
}

#[test]
fn a_fight_with_a_player_makes_the_wait_long() {
    let mut game = Game::new();
    let host = game.player();
    let rival = game.guest(7, START + Vec2::X);
    game.steps(2);
    game.hit(rival, SpellId::Slash, &[host], 5.0);
    game.steps(3);
    knock_out(&mut game, host);
    assert!((left(&game, host) - KO_PVP_TIME).abs() < 1.0);
    assert_eq!(sacks(&mut game), 0);
}

#[test]
fn who_is_finished_leaves_everything() {
    let (mut game, host, rival) = with_a_rival();
    game.command_from(rival, PlayerCommand::Finish(host));
    game.seconds(1.0);
    assert!(game.has::<Executing>(rival));
    game.seconds(f64::from(FINISH_TIME));
    assert!(game.has::<Dead>(host) && !game.has::<KnockedOut>(host));
    assert!(carried(&mut game, host).is_empty());
    assert_eq!(sacks(&mut game), 1);
    assert_eq!(game.get::<DamageRecap>(host).killer(), Some("Ospite 7"));

    // Only a little later, and only when they ask.
    game.ask_respawn(host);
    assert!(game.has::<Dead>(host));
    game.respawn(host);
    assert!(!game.has::<Dead>(host));
}

#[test]
fn a_blow_stops_who_is_finishing() {
    let (mut game, host, rival) = with_a_rival();
    game.command_from(rival, PlayerCommand::Finish(host));
    game.seconds(1.0);
    assert!(game.has::<Executing>(rival));
    let goblin = monster(&mut game);
    game.steps(1);
    game.hit(goblin, SpellId::Slash, &[rival], 1.0);
    game.steps(3);
    assert!(!game.has::<Executing>(rival));
    game.seconds(f64::from(FINISH_TIME));
    assert!(game.has::<KnockedOut>(host));
    assert_eq!(sacks(&mut game), 0);
}

#[test]
fn a_player_who_takes_the_last_health_kills_at_once() {
    let mut game = Game::new();
    let host = game.player();
    let rival = game.guest(7, START + Vec2::X);
    game.steps(2);
    game.hit(rival, SpellId::Slash, &[host], 100_000.0);
    game.steps(3);
    assert!(game.has::<Dead>(host) && !game.has::<KnockedOut>(host));
    assert_eq!(sacks(&mut game), 1);
}
