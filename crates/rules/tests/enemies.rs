//! Camp enemies fight with the same weapons and controls as players.

mod common;

use bevy::prelude::*;
use common::{ARENA, Game, START};
use drago_rules::{
    actors::{ActorKind, enemies::Minion},
    combat::{
        attack::AutoAttack,
        damage::{Health, Shielded},
        definition::Dose,
        mana::Mana,
        spells::{SpellId, StatusId},
        status::{Given, Statuses},
    },
    world::grid::{Camp, Map},
};

fn camp() -> (Game, Entity) {
    let mut map = Map::open(START, ARENA);
    map.camps.push(Camp {
        position: START + Vec2::X * 10.0,
        members: vec![ActorKind::Shaman],
    });
    let mut game = Game::on(map);
    let world = game.app.world_mut();
    let enemy = world
        .query_filtered::<Entity, With<Minion>>()
        .single(world)
        .unwrap();
    (game, enemy)
}

#[test]
fn an_empty_shaman_still_hits_and_taunt_changes_whom_it_hits() {
    let (mut game, enemy) = camp();
    let player = game.player();
    game.place(player, START + Vec2::X * 9.0);
    let other = game.guest(7, START + Vec2::X * 7.0);
    game.set(enemy, Mana::full(0.0));
    let full = game.health(player);
    game.steps(2);
    assert!(game.health(player) < full);
    assert_eq!(game.get::<AutoAttack>(enemy).target, Some(player));
    game.hit(player, SpellId::Slash, &[enemy], 40.0);
    let taunt = Dose::new(StatusId::Taunted.def());
    game.give(enemy, other, taunt, 1);
    game.seconds(1.5);
    assert_eq!(game.get::<AutoAttack>(enemy).target, Some(other));
    assert!(game.health(other) < full);
    game.seconds(1.7);
    assert_eq!(game.get::<Statuses>(enemy).taunted_by(), None);
    assert_eq!(game.get::<AutoAttack>(enemy).target, Some(other));
    // It goes back only to who does clearly more than the one who taunted it.
    game.hit(player, SpellId::Slash, &[enemy], 4.0);
    game.seconds(0.6);
    assert_eq!(game.get::<AutoAttack>(enemy).target, Some(other));
    game.hit(player, SpellId::Slash, &[enemy], 8.0);
    game.seconds(0.6);
    assert_eq!(game.get::<AutoAttack>(enemy).target, Some(player));
}

#[test]
fn neither_players_nor_the_dragon_can_be_taunted() {
    let mut game = Game::new();
    let player = game.player();
    let dragon = game.dragon();
    let other = game.guest(7, START + Vec2::X);
    for who in [player, dragon] {
        let taunt = Dose::new(StatusId::Taunted.def());
        assert_eq!(game.give(who, other, taunt, 1), Given::Refused);
        assert_eq!(game.get::<Statuses>(who).taunted_by(), None);
    }
}

#[test]
fn a_shielded_player_is_ignored_and_the_camp_resets() {
    let (mut game, enemy) = camp();
    let player = game.player();
    game.place(player, START + Vec2::X * 8.0);
    game.set(player, Shielded);
    game.place(enemy, START + Vec2::X * 7.0);
    game.set_health(enemy, 100.0);
    game.set(
        enemy,
        Mana {
            current: 0.0,
            max: 100.0,
        },
    );
    game.apply(enemy, StatusId::Silenced.def());
    game.seconds(1.3);
    assert_eq!(game.get::<AutoAttack>(enemy).target, None);
    assert_eq!(game.get::<Health>(enemy).fraction(), 1.0);
    assert_eq!(game.get::<Mana>(enemy).fraction(), 1.0);
    assert_eq!(game.get::<Statuses>(enemy).iter().count(), 0);
}
