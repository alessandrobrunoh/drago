//! Walking and fighting between high and low ground.

mod common;

use bevy::prelude::*;
use common::{ARENA, Game, START};
use drago_rules::{
    actors::{ActorKind, Position, player::PlayerCommand},
    combat::{damage::Health, spells::SpellId},
    world::{
        grid::{Camp, Map, Slope},
        heights::FLOOR,
    },
};

/// Edge of the high ground, which is on the side of the smaller x.
const EDGE: i32 = 102;
/// Middle of its only stairs.
const STAIRS: i32 = 106;

/// The player starts on high ground, two steps from the edge.
fn terrace() -> Map {
    let mut map = Map::open(START, ARENA);
    for y in 90..112 {
        for x in 90..EDGE {
            map.tile_mut(IVec2::new(x, y)).unwrap().set_height(FLOOR);
        }
    }
    for y in STAIRS - 1..=STAIRS + 1 {
        for step in 0..FLOOR {
            let at = IVec2::new(EDGE + i32::from(step), y);
            let tile = map.tile_mut(at).unwrap();
            tile.set_stairs(Slope::X, FLOOR - 1 - step);
        }
    }
    map.round_edges();
    map
}

const ABOVE: Vec2 = Vec2::new(EDGE as f32 - 0.5, 100.5);
const BELOW: Vec2 = Vec2::new(EDGE as f32 + 0.6, 100.5);

#[test]
fn a_player_stops_at_the_edge_and_has_to_choose_the_stairs() {
    let mut game = Game::on(terrace());
    let player = game.player();
    let top = f32::from(FLOOR);
    let mut last = game.get::<Position>(player).0;
    let middle = STAIRS as f32 + 0.5;
    for (goal, end, height) in [
        (BELOW, ABOVE, top),
        (Vec2::new(100.5, middle), Vec2::new(100.5, middle), top),
        (Vec2::new(105.5, middle), Vec2::new(105.5, middle), 0.0),
        (BELOW, BELOW, 0.0),
        // Up there again: the wall is in front.
        (ABOVE, BELOW, 0.0),
    ] {
        game.command(PlayerCommand::MoveTo(goal));
        for _ in 0..200 {
            game.steps(1);
            let next = game.get::<Position>(player).0;
            let map = game.resource::<Map>();
            assert!((map.height(next) - map.height(last)).abs() < 0.4, "{next}");
            last = next;
        }
        assert!(last.distance(end) < 0.6, "{last} going to {goal}");
        assert_eq!(game.resource::<Map>().height(last), height, "{goal}");
    }
}

#[test]
fn blows_do_not_cross_a_cliff_but_arrows_do() {
    let mut game = Game::on(terrace());
    let player = game.player();
    let is_whole = |game: &Game, unit| game.get::<Health>(unit).fraction() >= 1.0;
    for (from, to) in [(ABOVE, BELOW), (BELOW, ABOVE)] {
        let target = game.dummy(ActorKind::Goblin, to);
        game.place(player, from);
        for spell in [SpellId::Slash, SpellId::RunicSpin, SpellId::StunningBlow] {
            game.cast(player, spell, to, Some(target));
            game.seconds(1.5);
            assert!(is_whole(&game, target), "{spell:?} from {from}");
        }
        game.cast(player, SpellId::Arrow, to, Some(target));
        game.seconds(1.5);
        assert!(!is_whole(&game, target), "arrow from {from}");
        game.app.world_mut().despawn(target);
    }
}

#[test]
fn who_attacks_someone_below_does_not_go_down_alone() {
    let mut game = Game::on(terrace());
    let player = game.player();
    let target = game.dummy(ActorKind::Goblin, BELOW);
    game.place(player, ABOVE);
    game.command(PlayerCommand::Attack(target));
    game.seconds(7.0);
    let map = game.resource::<Map>();
    let height = map.height(game.get::<Position>(player).0);
    assert_eq!(height, f32::from(FLOOR));
    assert!(game.get::<Health>(target).fraction() >= 1.0);
}

#[test]
fn enemies_climb_to_reach_a_player() {
    let mut map = terrace();
    map.camps.push(Camp {
        position: BELOW.floor() + 0.5,
        members: vec![ActorKind::Goblin],
    });
    let mut game = Game::on(map);
    let player = game.player();
    game.place(player, ABOVE);
    game.seconds(1.0);
    assert!(game.get::<Health>(player).fraction() >= 1.0);
    game.seconds(8.0);
    assert!(game.get::<Health>(player).fraction() < 1.0);
}
