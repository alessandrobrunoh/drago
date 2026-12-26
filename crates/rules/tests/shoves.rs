mod common;

use bevy::prelude::*;
use common::{Game, START};
use drago_rules::{
    actors::{ActorKind, Body, Facing, Mover, Position},
    combat::{
        damage::Dead,
        shove::Shove,
        spells::{SpellId, StatusId},
    },
    social::Party,
    world::{grid::Map, pathfinding::is_line_clear},
};

fn x(game: &Game, who: Entity) -> f32 {
    game.get::<Position>(who).0.x - START.x
}

fn block(game: &mut Game, offset: i32) {
    game.resource_mut::<Map>()
        .tile_mut(START.as_ivec2() + IVec2::X * offset)
        .unwrap()
        .block();
}

#[test]
fn a_push_stops_at_a_wall_and_cancels_the_old_path() {
    let mut game = Game::new();
    block(&mut game, 3);
    let player = game.player();
    let target = game.dummy(ActorKind::Goblin, START + Vec2::X * 2.0);
    game.cast(player, SpellId::Shockwave, START + Vec2::X, None);
    game.seconds(0.3);
    let at = game.get::<Position>(target).0;
    assert!(x(&game, target) > 2.0 && x(&game, target) < 2.5);
    assert!(is_line_clear(game.resource::<Map>(), at, at));
    assert!(!game.has::<Shove>(target));

    let mut mover = Mover::default();
    mover.go_to(game.resource::<Map>(), START, START + Vec2::Y * 5.0);
    game.set(player, mover);
    game.set(player, Shove::forced(Vec2::X, 2.0, 0.3));
    game.steps(17);
    assert!(game.has::<Shove>(player));
    game.steps(1);
    assert!(!game.has::<Shove>(player));
    assert!(!game.get::<Mover>(player).is_moving());
    assert!((x(&game, player) - 2.0).abs() < 0.001);
}

#[test]
fn a_dead_character_stops_moving() {
    let mut game = Game::new();
    let who = game.dummy(ActorKind::Goblin, START);
    game.set(who, Shove::forced(Vec2::X, 2.0, 0.3));
    game.set(who, Dead);
    game.steps(1);
    assert!(!game.has::<Shove>(who));
    assert_eq!(x(&game, who), 0.0);
}

#[test]
fn a_chain_pulls_only_until_the_bodies_touch() {
    let mut game = Game::new();
    let player = game.player();
    let target = game.dummy(ActorKind::Goblin, START + Vec2::X * 6.0);
    game.cast(player, SpellId::Chain, START + Vec2::X, None);
    game.seconds(1.3);
    let gap = game.get::<Body>(player).0 + game.get::<Body>(target).0;
    assert!((x(&game, target) - gap).abs() < 0.001);
    assert!(!game.has::<Shove>(target));
}

#[test]
fn a_dash_runs_its_distance_or_stops_at_the_first_obstacle() {
    for wall in [false, true] {
        let mut game = Game::new();
        let player = game.player();
        if wall {
            block(&mut game, 2);
        }
        game.cast(player, SpellId::Dodge, START + Vec2::X, None);
        game.steps(1);
        assert!(game.has::<Shove>(player));
        game.seconds(0.3);
        assert!(!game.has::<Shove>(player));
        let distance = x(&game, player);
        if wall {
            assert!((1.2..1.5).contains(&distance));
        } else {
            assert!((distance - 3.5).abs() < 0.001);
        }
    }
}

#[test]
fn a_charge_stops_on_the_first_enemy_and_runs_contact_once() {
    let mut game = Game::new();
    let player = game.player();
    let near = game.dummy(ActorKind::Goblin, START + Vec2::X * 2.0);
    let far = game.dummy(ActorKind::Goblin, START + Vec2::X * 4.0);
    let full = game.health(near);
    game.cast(player, SpellId::Charge, START + Vec2::X, None);
    game.seconds(0.4);
    assert!(!game.has::<Shove>(player));
    let gap = game.get::<Body>(player).0 + game.get::<Body>(near).0;
    assert!((x(&game, player) + gap - 2.0).abs() < 0.001);
    assert!(game.has_status(near, StatusId::Rooted.def()));
    assert!(game.has_status(player, StatusId::Hardened.def()));
    assert!(game.health(near) < full && game.health(near) > full - 70.0);
    assert_eq!(game.health(far), full);
}

#[test]
fn a_blink_crosses_an_obstacle_but_not_the_edge() {
    let mut game = Game::new();
    block(&mut game, 2);
    let player = game.player();
    game.cast(player, SpellId::LightStep, START + Vec2::X, None);
    game.steps(1);
    assert_eq!(x(&game, player), 4.0);

    let edge = Vec2::new(1.5, START.y);
    let caster = game.dummy(ActorKind::Player, edge);
    game.cast(caster, SpellId::LightStep, edge - Vec2::X, None);
    game.steps(1);
    let at = game.get::<Position>(caster).0;
    assert!((0.23..0.25).contains(&at.x));
    assert!(is_line_clear(game.resource::<Map>(), at, at));
}

#[test]
fn roots_block_both_kinds_of_leap() {
    let mut game = Game::new();
    let player = game.player();
    game.apply(player, StatusId::Rooted.def());
    for spell in [SpellId::Dodge, SpellId::LightStep] {
        game.cast(player, spell, START + Vec2::X, None);
        game.seconds(0.3);
        assert_eq!(x(&game, player), 0.0);
    }
}

#[test]
fn a_wall_repels_and_burns_enemies_only() {
    let mut game = Game::new();
    let player = game.player();
    let wall = START + Vec2::X * 3.0;
    let ally = game.guest(1, wall + Vec2::Y);
    game.set(player, Party(1));
    game.set(ally, Party(1));
    let enemy = game.dummy(ActorKind::Goblin, wall - Vec2::Y);
    game.set(enemy, Facing(-Vec2::X));
    game.cast(player, SpellId::FireWall, wall, None);
    game.seconds(0.7);
    assert_eq!(x(&game, ally), 3.0);
    assert!(!game.has_status(ally, StatusId::Burning.def()));
    assert!(x(&game, enemy) > 3.5);
    assert!(game.has_status(enemy, StatusId::Burning.def()));
}

#[test]
fn a_dash_gets_past_a_wall_of_fire() {
    let mut game = Game::new();
    let player = game.player();
    let wall = START + Vec2::X * 3.0;
    let enemy = game.dummy(ActorKind::Goblin, wall + Vec2::X * 1.5);
    game.cast(player, SpellId::FireWall, wall, None);
    game.seconds(0.7);
    assert!((x(&game, enemy) - 4.5).abs() < 0.001, "out of the wall");
    game.cast(enemy, SpellId::Dodge, START, None);
    game.seconds(0.3);
    assert!((x(&game, enemy) - 1.0).abs() < 0.001);
}

#[test]
fn walking_during_a_channel_is_slower_and_keeps_the_aim() {
    let mut game = Game::new();
    let caster = game.dummy(ActorKind::Player, START);
    game.cast(caster, SpellId::FireTongue, START + Vec2::X, None);
    game.steps(1);
    let mut mover = Mover::default();
    mover.go_to(game.resource::<Map>(), START, START + Vec2::Y * 6.0);
    game.set(caster, mover);
    game.seconds(1.0);
    let walked = game.get::<Position>(caster).0.y - START.y;
    assert!((2.3..2.41).contains(&walked));
    assert_eq!(game.get::<Facing>(caster).0, Vec2::X);

    game.apply(caster, StatusId::Chilled.def());
    game.apply(caster, StatusId::Hampered.def());
    game.seconds(1.0);
    let slowed = game.get::<Position>(caster).0.y - START.y - walked;
    assert!((slowed - 4.0 * 0.3 * 0.6).abs() < 0.01);
}
