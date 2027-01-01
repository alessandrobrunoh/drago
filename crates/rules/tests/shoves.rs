mod common;

use bevy::prelude::*;
use common::{Game, START};
use drago_rules::{
    actors::{ActorKind, Body, Facing, Mover, Position, player::PlayerCommand},
    combat::{
        damage::Dead,
        shove::Shove,
        spells::{SpellId, StatusId},
    },
    items::{
        catalog::{ItemId, Rune, Slot},
        inventory::{Inventory, Item, Place},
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
    game.cast(player, SpellId::Gale, START + Vec2::X, None);
    game.seconds(0.8);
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
        game.cast(player, SpellId::Roll, START + Vec2::X, None);
        game.steps(1);
        assert!(game.has::<Shove>(player));
        game.seconds(0.6);
        assert!(!game.has::<Shove>(player));
        let distance = x(&game, player);
        if wall {
            assert!((1.2..1.5).contains(&distance));
        } else {
            assert!((distance - 4.5).abs() < 0.001);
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
    game.cast(player, SpellId::MirrorStep, START + Vec2::X, None);
    game.seconds(0.5);
    assert_eq!(x(&game, player), 5.0);

    let edge = Vec2::new(1.5, START.y);
    let caster = game.dummy(ActorKind::Player, edge);
    game.cast(caster, SpellId::MirrorStep, edge - Vec2::X, None);
    game.seconds(0.5);
    let at = game.get::<Position>(caster).0;
    assert!((0.23..0.25).contains(&at.x));
    assert!(is_line_clear(game.resource::<Map>(), at, at));
}

#[test]
fn roots_block_both_kinds_of_leap() {
    let mut game = Game::new();
    let player = game.player();
    game.apply(player, StatusId::Rooted.def());
    for spell in [SpellId::Roll, SpellId::MirrorStep] {
        game.cast(player, spell, START + Vec2::X, None);
        game.seconds(0.6);
        assert_eq!(x(&game, player), 0.0);
    }
}

/// Raises a wall of stone across the way east, a step and a half ahead of the
/// caster. Who comes from the other side touches it at 2.15.
fn raise_wall(game: &mut Game, caster: Entity) {
    let mut staff = Item::new(ItemId::RunicRod);
    staff.rune = Some(Rune::Stone);
    let mut inventory = game.inventory(caster);
    *inventory = Inventory::empty();
    assert!(inventory.put(Place::Equipped(Slot::Weapon), staff));
    game.steps(2);
    game.cast(caster, SpellId::RunicBarrier, START + Vec2::X * 3.0, None);
    game.seconds(0.5);
}

#[test]
fn a_wall_of_stone_stops_enemies_only() {
    let mut game = Game::new();
    let player = game.player();
    let beyond = START + Vec2::X * 4.0;
    let ally = game.guest(1, beyond + Vec2::Y);
    game.set(player, Party(1));
    game.set(ally, Party(1));
    let enemy = game.dummy(ActorKind::Goblin, beyond - Vec2::Y);
    raise_wall(&mut game, player);

    let goal = START - Vec2::X * 2.0;
    game.command_from(ally, PlayerCommand::MoveTo(goal + Vec2::Y));
    let mut mover = Mover::default();
    mover.go_to(game.resource::<Map>(), beyond - Vec2::Y, goal - Vec2::Y);
    game.set(enemy, mover);
    game.seconds(2.0);
    assert!(x(&game, ally) < -1.5, "{}", x(&game, ally));
    let stopped = x(&game, enemy);
    assert!((2.1..2.3).contains(&stopped), "{stopped}");
}

#[test]
fn a_wall_of_stone_stops_a_dash_but_not_a_blink() {
    let mut game = Game::new();
    let player = game.player();
    let enemy = game.dummy(ActorKind::Goblin, START + Vec2::X * 3.0);
    raise_wall(&mut game, player);
    game.cast(enemy, SpellId::Roll, START, None);
    game.seconds(0.6);
    assert!(!game.has::<Shove>(enemy));
    let stopped = x(&game, enemy);
    assert!((2.1..2.4).contains(&stopped), "{stopped}");

    game.cast(enemy, SpellId::MirrorStep, START, None);
    game.seconds(0.5);
    assert!((x(&game, enemy) - (stopped - 5.0)).abs() < 0.001);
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

    // Two different slows add up.
    game.apply(caster, StatusId::Staggered.def());
    game.apply(caster, StatusId::Hampered.def());
    game.seconds(1.0);
    let slowed = game.get::<Position>(caster).0.y - START.y - walked;
    assert!((slowed - 4.0 * 0.35 * 0.6).abs() < 0.01);
}
