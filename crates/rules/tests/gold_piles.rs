//! The piles of Gold on the ground: who picks them up, when, and that no Gold is
//! lost or made twice on the way.

mod common;

use bevy::prelude::*;
use common::{ARENA, Game, START};
use drago_rules::{
    actors::{
        ActorKind, Position,
        enemies::{Called, Minion},
        player::PlayerCommand,
    },
    combat::{damage::Dead, knocked_out::KnockedOut},
    config::{SACK_TIME, START_GOLD},
    gold::{Gold, GoldReason, Ledger},
    items::{
        catalog::ItemId,
        inventory::Item,
        pile::GoldPile,
        sack::{Fallen, Sack},
    },
    mounts::{Calling, Riding},
    world::{
        grid::{Camp, Map, tile_center, tile_of},
        heights::FLOOR,
    },
};

/// A tile far from where the player starts.
const FAR: IVec2 = IVec2::new(130, 130);

/// Something falls in the middle of a tile.
fn drop_at(game: &mut Game, tile: IVec2, gold: u64, items: &[Item]) {
    game.app.world_mut().write_message(Fallen {
        name: "Goblin".to_owned(),
        position: tile_center(tile),
        gold,
        items: items.to_vec(),
    });
    game.steps(2);
}

fn piles(game: &mut Game) -> Vec<(u64, Vec2)> {
    let world = game.app.world_mut();
    let mut found = world.query::<(&GoldPile, &Position)>();
    found
        .iter(world)
        .map(|(pile, position)| (pile.amount, position.0))
        .collect()
}

fn sacks(game: &mut Game) -> usize {
    let world = game.app.world_mut();
    world.query::<&Sack>().iter(world).count()
}

fn gold(game: &Game, player: Entity) -> u64 {
    game.get::<Gold>(player).0
}

fn counted(game: &Game, reason: GoldReason) -> u64 {
    game.resource::<Ledger>().total(reason)
}

fn start() -> IVec2 {
    tile_of(START)
}

#[test]
fn an_enemy_leaves_a_pile_but_not_one_that_was_called() {
    let mut map = Map::open(START, ARENA);
    map.camps.push(Camp {
        position: START + Vec2::X * 9.0,
        members: vec![ActorKind::Goblin, ActorKind::Goblin],
    });
    let mut game = Game::on(map);
    let world = game.app.world_mut();
    let goblins: Vec<Entity> = world
        .query_filtered::<Entity, With<Minion>>()
        .iter(world)
        .collect();
    let [first, called] = goblins[..] else {
        panic!("two goblins");
    };
    game.set(called, Called);
    for goblin in [first, called] {
        game.set_health(goblin, 0.0);
    }
    game.seconds(1.5);
    let left = piles(&mut game);
    let [(amount, _)] = left[..] else {
        panic!("one pile: {left:?}");
    };
    let range = ActorKind::Goblin.def().gold;
    assert!((range.least.into()..=range.most.into()).contains(&amount));
    // What enemies leave is new, and is written down.
    assert_eq!(counted(&game, GoldReason::Enemies), amount);
}

#[test]
fn the_items_go_in_a_sack_and_the_gold_in_a_pile_beside_it() {
    let mut game = Game::new();
    drop_at(&mut game, FAR, 0, &[Item::new(ItemId::PlateHelmet)]);
    assert_eq!((sacks(&mut game), piles(&mut game).len()), (1, 0));

    drop_at(
        &mut game,
        FAR + IVec2::X * 10,
        12,
        &[Item::new(ItemId::PlateBoots)],
    );
    assert_eq!(sacks(&mut game), 2);
    let [(12, at)] = piles(&mut game)[..] else {
        panic!("one pile");
    };
    let world = game.app.world_mut();
    let mut places = world.query_filtered::<&Position, With<Sack>>();
    for place in places.iter(world) {
        assert!(place.0.distance(at) > 0.7, "nothing hides the pile");
    }

    // Only Gold: no sack. Piles do not merge, nor hide each other.
    drop_at(&mut game, FAR + IVec2::Y * 10, 3, &[]);
    drop_at(&mut game, FAR + IVec2::Y * 10, 4, &[]);
    assert_eq!(sacks(&mut game), 2);
    let found = piles(&mut game);
    assert_eq!(found.len(), 3);
    for (index, (_, one)) in found.iter().enumerate() {
        for (_, other) in &found[index + 1..] {
            assert!(one.distance(*other) > 0.7, "{one} {other}");
        }
    }
}

#[test]
fn a_pile_is_picked_up_from_the_tiles_around_without_a_click() {
    for offset in [
        IVec2::ZERO,
        IVec2::X,
        IVec2::new(-1, 1),
        IVec2::new(1, -1),
        IVec2::NEG_ONE,
    ] {
        let mut game = Game::new();
        let player = game.player();
        drop_at(&mut game, start() + offset, 17, &[]);
        game.seconds(1.0);
        assert_eq!(gold(&game, player), START_GOLD + 17, "{offset}");
        assert!(piles(&mut game).is_empty());
    }
    // One tile farther, in any direction, is too far.
    for offset in [IVec2::X * 2, IVec2::new(-2, 1), IVec2::new(1, -2)] {
        let mut game = Game::new();
        let player = game.player();
        drop_at(&mut game, start() + offset, 17, &[]);
        game.seconds(1.0);
        assert_eq!(gold(&game, player), START_GOLD, "{offset}");
        assert_eq!(piles(&mut game).len(), 1);
    }
}

#[test]
fn walking_by_is_enough() {
    let mut game = Game::new();
    let player = game.player();
    drop_at(&mut game, start() + IVec2::X * 4, 9, &[]);
    game.seconds(1.0);
    assert_eq!(gold(&game, player), START_GOLD);
    game.command(PlayerCommand::MoveTo(START + Vec2::X * 6.0));
    game.seconds(3.0);
    assert_eq!(gold(&game, player), START_GOLD + 9);
}

#[test]
fn a_pile_waits_half_a_second() {
    let mut game = Game::new();
    let player = game.player();
    drop_at(&mut game, start() + IVec2::X, 5, &[]);
    game.seconds(0.3);
    assert_eq!(gold(&game, player), START_GOLD);
    assert_eq!(piles(&mut game).len(), 1);
    game.seconds(0.4);
    assert_eq!(gold(&game, player), START_GOLD + 5);
}

#[test]
fn a_cliff_keeps_a_pile_out_of_reach() {
    let mut map = Map::open(START, ARENA);
    for y in 95..106 {
        for x in 101..106 {
            map.tile_mut(IVec2::new(x, y)).unwrap().set_height(FLOOR);
        }
    }
    map.round_edges();
    let mut game = Game::on(map);
    let player = game.player();
    drop_at(&mut game, start() + IVec2::X, 5, &[]);
    game.seconds(1.0);
    assert_eq!(gold(&game, player), START_GOLD);
    assert_eq!(piles(&mut game).len(), 1);
}

#[test]
fn the_dead_and_the_knocked_out_pick_up_nothing() {
    for is_knocked_out in [false, true] {
        let mut game = Game::new();
        let player = game.player();
        game.slay(player);
        if is_knocked_out {
            game.set(player, KnockedOut { left: 60.0 });
        }
        drop_at(&mut game, start() + IVec2::X, 5, &[]);
        game.seconds(1.0);
        assert!(game.has::<Dead>(player));
        assert_eq!(gold(&game, player), START_GOLD);
        assert_eq!(piles(&mut game).len(), 1);
    }
}

#[test]
fn a_rider_picks_up_too() {
    let mut game = Game::new();
    let player = game.player();
    game.command(PlayerCommand::Mount);
    game.steps(3);
    let left = game.get::<Calling>(player).remaining();
    game.seconds(f64::from(left) + 0.05);
    assert!(game.has::<Riding>(player));
    drop_at(&mut game, start() + IVec2::Y, 5, &[]);
    game.seconds(1.0);
    assert_eq!(gold(&game, player), START_GOLD + 5);
}

#[test]
fn all_of_it_goes_to_the_nearest_one() {
    let mut game = Game::new();
    let spot = tile_center(FAR);
    let farther = game.guest(7, spot + Vec2::X * 1.2);
    let nearer = game.guest(8, spot - Vec2::X * 0.6);
    drop_at(&mut game, FAR, 11, &[]);
    game.seconds(1.0);
    assert_eq!(gold(&game, nearer), START_GOLD + 11);
    assert_eq!(gold(&game, farther), START_GOLD);
    assert!(piles(&mut game).is_empty());
}

#[test]
fn a_pile_nobody_takes_is_lost_and_written_down() {
    let mut game = Game::new();
    drop_at(&mut game, FAR, 25, &[]);
    game.seconds(f64::from(SACK_TIME) - 2.0);
    assert_eq!(piles(&mut game).len(), 1);
    game.seconds(3.0);
    assert!(piles(&mut game).is_empty());
    assert_eq!(counted(&game, GoldReason::Expired), 25);
}

#[test]
fn every_gold_is_in_one_place() {
    let mut game = Game::new();
    let player = game.player();
    // As if enemies had left it.
    let near = [(start() + IVec2::X, 8), (start() - IVec2::Y, 13)];
    let far = [(FAR, 40), (FAR + IVec2::X * 5, 2)];
    for (tile, amount) in near.into_iter().chain(far) {
        drop_at(&mut game, tile, amount, &[]);
    }
    let made = 8 + 13 + 40 + 2;
    let total = |game: &mut Game| {
        let lying: u64 = piles(game).iter().map(|(amount, _)| amount).sum();
        lying + gold(game, player) - START_GOLD + counted(game, GoldReason::Expired)
    };
    assert_eq!(total(&mut game), made);
    game.seconds(1.0);
    assert_eq!(total(&mut game), made);
    assert_eq!(gold(&game, player), START_GOLD + 21);
    game.seconds(f64::from(SACK_TIME));
    assert_eq!(total(&mut game), made);
    assert_eq!(counted(&game, GoldReason::Expired), 42);
}
