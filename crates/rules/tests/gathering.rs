//! Taking wood, stone and ore from the world.

mod common;

use bevy::prelude::*;
use common::{ARENA, Game, START};
use drago_rules::{
    actors::{
        ActorKind, Position,
        player::{Order, PlayerCommand},
    },
    battle::Queued,
    combat::{
        cast::Aim,
        shove::Shove,
        spells::{SpellId, StatusId},
    },
    config::{PIECES, REGROWTH, REGROWTH_NEAR, STACK},
    gathering::{Deposit, Gathering, piece_time, pieces_left},
    items::{
        catalog::{ItemId, Slot, Source},
        inventory::{Inventory, Item, Place, SpellKey},
    },
    mounts::{Parked, Riding},
    social::SocialCommand,
    world::{
        grid::{Map, Prop, Zone, tile_center, tile_of},
        pathfinding::is_line_clear,
        sources::Vein,
    },
};

const TOOL: Place = Place::Equipped(Slot::Tool);

/// An open field with a single tree or rock, at least some tiles from the start,
/// and the player next to it.
fn field(source: Source, tier: u8, far: i32) -> (Game, Entity, IVec2) {
    let mut map = Map::open(START, ARENA);
    let zone = [Zone::Meadow, Zone::Rocks, Zone::Ash][usize::from(tier) - 1];
    let prop = match source {
        Source::Wood => Prop::Oak,
        Source::Stone | Source::Ore => Prop::Boulder,
    };
    let is_right = |map: &Map, at| {
        let vein = Vein { source, tier };
        map.vein(at) == Some(vein)
    };
    // Some trees would be giants, and not every rock has a vein.
    let at = (far..)
        .map(|x| tile_of(START) + IVec2::X * x)
        .find(|at| {
            let tile = map.tile_mut(*at).expect("inside the map");
            tile.set_zone(zone);
            tile.set_prop(Some(prop));
            let is_found = is_right(&map, *at);
            if !is_found {
                map.tile_mut(*at).expect("still there").set_prop(None);
            }
            is_found
        })
        .expect("there is always one");
    let mut game = Game::on(map);
    let player = game.player();
    game.place(player, next_to(at));
    (game, player, at)
}

fn next_to(at: IVec2) -> Vec2 {
    tile_center(at - IVec2::X)
}

/// Orders to gather and waits for the first blow.
fn begin(game: &mut Game, player: Entity, at: IVec2) {
    game.command_from(player, PlayerCommand::Gather(at));
    for _ in 0..600 {
        game.steps(1);
        if game.has::<Gathering>(player) {
            return;
        }
    }
    panic!("the player never starts");
}

fn left(game: &mut Game, at: IVec2) -> u8 {
    let world = game.app.world_mut();
    let mut deposits = world.query::<&Deposit>();
    pieces_left(at, deposits.iter(world))
}

fn wood(game: &mut Game, player: Entity) -> u32 {
    game.inventory(player).count(ItemId::LightWood)
}

#[test]
fn the_right_tool_is_faster() {
    let tools = [
        None,
        Some(ItemId::Axe),
        Some(ItemId::Axe2),
        Some(ItemId::Axe3),
    ];
    for (tier, times) in [
        (1, [2.0, 1.2, 0.8, 0.5]),
        (2, [4.0, 2.4, 1.6, 1.0]),
        (3, [6.0, 3.6, 2.4, 1.5]),
    ] {
        let source = Source::Wood;
        let vein = Vein { source, tier };
        for (tool, expected) in tools.into_iter().zip(times) {
            let time = piece_time(vein, tool);
            assert!((time - expected).abs() < 1e-4, "{tier} {tool:?}: {time}");
        }
        assert_eq!(piece_time(vein, Some(ItemId::Pickaxe3)), times[0]);
    }

    // It works only when it is worn.
    for (source, is_worn, time) in [
        (Source::Wood, true, 1.2),
        (Source::Wood, false, 2.0),
        (Source::Stone, true, 2.0),
    ] {
        let (mut game, player, at) = field(source, 1, 3);
        let place = if is_worn { TOOL } else { Place::Bag(9) };
        let axe = Item::new(ItemId::Axe);
        assert!(game.inventory(player).put(place, axe));
        begin(&mut game, player, at);
        game.seconds(time - 0.1);
        assert_eq!(left(&mut game, at), PIECES);
        game.seconds(0.2);
        assert_eq!(left(&mut game, at), PIECES - 1);
    }
}

fn tool_for(source: Source, tier: u8) -> ItemId {
    ItemId::ALL
        .into_iter()
        .find(|item| item.def().gathers == Some(source) && item.def().tier == Some(tier))
        .expect("one for each source and tier")
}

#[test]
fn better_materials_need_the_right_tool() {
    for source in Source::ALL {
        let other = if source == Source::Wood {
            Source::Ore
        } else {
            Source::Wood
        };
        for tier in 2..=3 {
            let (mut game, player, at) = field(source, tier, 3);
            let mut refused = vec![
                (TOOL, None),
                (TOOL, Some(tool_for(other, 3))),
                // Good, but in the bag.
                (Place::Bag(9), Some(tool_for(source, 3))),
            ];
            if tier == 3 {
                refused.push((TOOL, Some(tool_for(source, 1))));
            }
            for (place, tool) in refused {
                let mut inventory = Inventory::default();
                if let Some(tool) = tool {
                    assert!(inventory.put(place, Item::new(tool)));
                }
                game.set(player, inventory);
                game.command(PlayerCommand::Gather(at));
                game.steps(3);
                assert_eq!(game.get::<Order>(player), Order::None, "{at} {tool:?}");
                assert!(!game.has::<Gathering>(player), "{source:?} {tier} {tool:?}");
            }
            for tool in (tier - 1)..=3 {
                let mut inventory = Inventory::default();
                assert!(inventory.put(TOOL, Item::new(tool_for(source, tool))));
                game.set(player, inventory);
                begin(&mut game, player, at);
                game.command(PlayerCommand::Stop);
                game.steps(2);
            }
        }
    }
}

#[test]
fn who_has_no_tool_does_not_even_leave() {
    let (mut game, player, at) = field(Source::Wood, 2, 12);
    game.place(player, START);
    game.command(PlayerCommand::Mount);
    game.seconds(3.2);
    assert!(game.has::<Riding>(player));
    game.command(PlayerCommand::Gather(at));
    game.seconds(1.0);
    assert!(game.has::<Riding>(player));
    assert_eq!(game.get::<Position>(player).0, START);

    // Without the tool on the way, one stops there.
    let axe = Item::new(ItemId::Axe);
    assert!(game.inventory(player).put(TOOL, axe));
    game.command(PlayerCommand::Gather(at));
    game.seconds(0.5);
    let is_leaving = game.get::<Position>(player).0 != START;
    assert!(is_leaving && !game.has::<Gathering>(player));
    game.set(player, Inventory::default());
    game.steps(2);
    assert_eq!(game.get::<Order>(player), Order::None);
}

#[test]
fn without_the_tool_the_gathering_stops() {
    // What is worn at the start, what later, and whether it is enough.
    for (before, after, is_enough) in [
        (ItemId::Axe2, None, false),
        (ItemId::Axe2, Some(ItemId::Axe), false),
        (ItemId::Axe2, Some(ItemId::Pickaxe3), false),
        (ItemId::Axe2, Some(ItemId::Axe3), true),
    ] {
        let (mut game, player, at) = field(Source::Wood, 3, 3);
        assert!(game.inventory(player).put(TOOL, Item::new(before)));
        begin(&mut game, player, at);
        // A piece takes 2.4 seconds with the first tool, 1.5 with the best one.
        game.seconds(2.2);
        let mut inventory = Inventory::default();
        if let Some(after) = after {
            assert!(inventory.put(TOOL, Item::new(after)));
        }
        game.set(player, inventory);
        game.steps(2);
        assert_eq!(game.has::<Gathering>(player), is_enough, "{after:?}");
        game.seconds(1.0);
        assert_eq!(left(&mut game, at), PIECES, "{after:?}");
        game.seconds(0.7);
        let taken = u8::from(is_enough);
        assert_eq!(left(&mut game, at), PIECES - taken, "{after:?}");
    }
}

#[test]
fn a_tree_is_reached_emptied_and_grows_again() {
    let mut game = Game::with_city();
    let player = game.player();
    let map = game.resource::<Map>();
    // Players do not go around walls on their own: nothing can be in the way.
    let (at, from) = (-20..=20)
        .flat_map(|y| (-20..=20).map(move |x| tile_of(START) + IVec2::new(x, y)))
        .filter(|at| map.vein(*at).map(|vein| vein.source) == Some(Source::Wood))
        .flat_map(|at| [IVec2::X, IVec2::Y, -IVec2::X, -IVec2::Y].map(|side| (at, side)))
        .map(|(at, side)| (at, tile_center(at + side * 5), tile_center(at + side)))
        .find(|(_, from, beside)| is_line_clear(map, *from, *beside))
        .map(|(at, from, _)| (at, from))
        .expect("the city has some");
    game.place(player, from);
    begin(&mut game, player, at);
    assert_eq!(game.get::<Order>(player), Order::None);
    for taken in 0..PIECES {
        assert_eq!(left(&mut game, at), PIECES - taken);
        assert_eq!(wood(&mut game, player), u32::from(taken));
        game.seconds(2.05);
    }
    assert_eq!(left(&mut game, at), 0);
    assert!(!game.has::<Gathering>(player));
    let inventory = game.inventory(player);
    let piles: Vec<Item> = inventory
        .items()
        .map(|(_, item)| item)
        .filter(|item| item.id == ItemId::LightWood)
        .collect();
    assert_eq!(piles, [Item::stack(ItemId::LightWood, PIECES)]);

    // There is nothing to take, and asking does nothing.
    game.command(PlayerCommand::Gather(at));
    game.steps(3);
    assert!(!game.has::<Gathering>(player));
    assert_eq!(game.get::<Order>(player), Order::None);

    game.seconds(f64::from(REGROWTH_NEAR) - 1.0);
    assert_eq!(left(&mut game, at), 0);
    game.seconds(1.5);
    assert_eq!(left(&mut game, at), PIECES);
}

#[test]
fn a_tree_left_halfway_grows_again_too() {
    let (mut game, player, at) = field(Source::Wood, 1, 60);
    begin(&mut game, player, at);
    game.seconds(2.1);
    game.command(PlayerCommand::Stop);
    game.steps(2);
    assert_eq!(left(&mut game, at), PIECES - 1);
    // Far from the city it takes longer.
    game.seconds(f64::from(REGROWTH) - 1.0);
    assert_eq!(left(&mut game, at), PIECES - 1);
    game.seconds(1.5);
    assert_eq!(left(&mut game, at), PIECES);
}

#[test]
fn doing_something_else_stops_the_gathering() {
    for index in 0..6 {
        let (mut game, player, at) = field(Source::Wood, 1, 3);
        let goblin = game.dummy(ActorKind::Goblin, START);
        let spell = game.inventory(player).spell(SpellKey::Q, false).unwrap();
        let aim = Aim {
            point: START,
            second_point: None,
            unit: Some(goblin),
        };
        let command = [
            PlayerCommand::MoveTo(START),
            PlayerCommand::KeepMoving(START),
            PlayerCommand::Cast { spell, aim },
            PlayerCommand::Attack(goblin),
            PlayerCommand::Stop,
            PlayerCommand::Mount,
        ][index];
        begin(&mut game, player, at);
        game.seconds(1.0);
        game.command(command);
        game.steps(2);
        assert!(!game.has::<Gathering>(player), "{command:?}");
        game.seconds(1.5);
        assert_eq!(wood(&mut game, player), 0, "{command:?}");
    }

    let suffer: [fn(&mut Game, Entity); 3] = [
        |game, player| {
            game.apply(player, StatusId::Stunned.def());
        },
        |game, player| game.set(player, Shove::forced(Vec2::NEG_X, 1.0, 0.2)),
        |game, player| game.set_health(player, 0.0),
    ];
    for (index, happen) in suffer.into_iter().enumerate() {
        let (mut game, player, at) = field(Source::Wood, 1, 3);
        begin(&mut game, player, at);
        happen(&mut game, player);
        game.steps(2);
        assert!(!game.has::<Gathering>(player), "{index}");
    }
}

#[test]
fn a_blow_does_not_stop_the_gathering() {
    let (mut game, player, at) = field(Source::Wood, 1, 3);
    let enemy = game.dummy(ActorKind::Goblin, next_to(at) - Vec2::X);
    begin(&mut game, player, at);
    let before = game.health(player);
    game.hit(enemy, SpellId::Slash, &[player], 50.0);
    // Neither does another click on the same tree.
    game.command(PlayerCommand::Gather(at));
    game.seconds(2.1);
    assert!(game.health(player) < before);
    assert_eq!(wood(&mut game, player), 1);
    assert!(game.has::<Gathering>(player));
}

#[test]
fn who_waits_for_a_battle_does_not_gather() {
    let (mut game, player, at) = field(Source::Wood, 1, 3);
    begin(&mut game, player, at);
    game.ask(player, SocialCommand::JoinBattle);
    game.steps(2);
    assert!(game.has::<Queued>(player) && !game.has::<Gathering>(player));
    game.command(PlayerCommand::Gather(at));
    game.seconds(3.0);
    assert!(!game.has::<Gathering>(player));
    assert_eq!(wood(&mut game, player), 0);
}

#[test]
fn two_people_never_take_the_same_piece() {
    let (mut game, host, at) = field(Source::Wood, 1, 3);
    let guest = game.guest(7, tile_center(at + IVec2::X));
    game.steps(2);
    for player in [host, guest] {
        game.command_from(player, PlayerCommand::Gather(at));
    }
    // Both finish in the same step, even the first time and for the last piece.
    for expected in [PIECES - 2, PIECES - 4, 0] {
        game.seconds(2.05);
        assert_eq!(left(&mut game, at), expected);
        let taken = wood(&mut game, host) + wood(&mut game, guest);
        assert_eq!(taken, u32::from(PIECES - expected));
    }
    game.steps(2);
    assert!(!game.has::<Gathering>(host) && !game.has::<Gathering>(guest));
    let world = game.app.world_mut();
    assert_eq!(world.query::<&Deposit>().iter(world).count(), 1);
}

#[test]
fn another_tool_starts_the_piece_again() {
    let (mut game, player, at) = field(Source::Wood, 1, 3);
    begin(&mut game, player, at);
    game.seconds(1.8);
    let axe = Item::new(ItemId::Axe3);
    assert!(game.inventory(player).put(TOOL, axe));
    game.seconds(0.3);
    assert_eq!(wood(&mut game, player), 0);
    assert_eq!(game.get::<Gathering>(player).tool, Some(ItemId::Axe3));
    game.seconds(0.3);
    assert_eq!(wood(&mut game, player), 1);
}

#[test]
fn a_full_bag_leaves_the_piece_where_it_is() {
    // Without a pile, and with one that has room for a single piece.
    for (pile, taken) in [(None, 0), (Some(STACK - 1), 1)] {
        let (mut game, player, at) = field(Source::Wood, 1, 3);
        let mut inventory = game.inventory(player);
        if let Some(count) = pile {
            assert!(inventory.add(Item::stack(ItemId::LightWood, count)));
        }
        while inventory.add(Item::new(ItemId::PlateBoots)) {}
        let before = inventory.count(ItemId::LightWood);
        begin(&mut game, player, at);
        game.seconds(2.1);
        assert!(!game.has::<Gathering>(player));
        assert_eq!(left(&mut game, at), PIECES - taken);
        let after = wood(&mut game, player);
        assert_eq!(after, before + u32::from(taken));
    }
}

#[test]
fn a_rider_gets_off_only_next_to_the_tree() {
    let (mut game, player, at) = field(Source::Wood, 1, 12);
    game.place(player, START);
    game.command(PlayerCommand::Mount);
    game.seconds(3.2);
    assert!(game.has::<Riding>(player));
    game.command(PlayerCommand::Gather(at));
    game.steps(10);
    assert!(game.has::<Riding>(player));
    begin(&mut game, player, at);
    assert!(!game.has::<Riding>(player));
    let spot = game.get::<Position>(player);
    let world = game.app.world_mut();
    let mut animals = world.query_filtered::<&Position, With<Parked>>();
    assert_eq!(animals.single(world).unwrap(), &spot);
    game.seconds(2.1);
    assert_eq!(wood(&mut game, player), 1);
}

#[test]
fn some_things_cannot_be_gathered() {
    let mut map = Map::open(START, ARENA);
    // Each one in its own row.
    let plant = |map: &mut Map, prop: Prop| {
        (3..)
            .map(|x| tile_of(START) + IVec2::new(x, prop as i32))
            .find(|at| {
                map.tile_mut(*at).unwrap().set_prop(Some(prop));
                let is_right = !matches!(prop, Prop::Oak) || map.is_giant(*at);
                if !is_right {
                    map.tile_mut(*at).unwrap().set_prop(None);
                }
                is_right
            })
            .unwrap()
    };
    let giant = plant(&mut map, Prop::Oak);
    let stump = plant(&mut map, Prop::Stump);
    let crystal = plant(&mut map, Prop::Crystal);
    let mut game = Game::on(map);
    let player = game.player();
    for at in [giant, stump, crystal, tile_of(START), IVec2::MAX] {
        if at != IVec2::MAX {
            game.place(player, next_to(at));
        }
        game.command(PlayerCommand::Gather(at));
        game.steps(3);
        assert_eq!(game.get::<Order>(player), Order::None, "{at}");
        assert!(!game.has::<Gathering>(player), "{at}");
    }
}
