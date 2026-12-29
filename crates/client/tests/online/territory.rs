//! The siege of the territory with more than one person: the walls in every map,
//! who joins late and what changes hands with a conquest.

use bevy::prelude::*;
use drago_client::{
    actors::{Position, player::PlayerCommand},
    items::{
        catalog::{ItemId, Slot},
        inventory::{Inventory, Item, Place},
    },
    siege::{
        Banner, Claiming, Guild, GuildId, GuildRank, Guilds, Phase, Plot, StructureRef, Territory,
    },
    world::{
        grid::Map,
        pathfinding::is_line_clear,
        territory::{BREACH, CLAIM_TIME, CLEARING, CORE_HEALTH, DECISIVE, SLOTS},
    },
};

use crate::network::{Network, START, find};

pub const DEFENDERS: GuildId = GuildId::Wolves;
pub const ATTACKERS: GuildId = GuildId::Ravens;
/// Slot of the gate on the west side.
pub const WEST_GATE: u8 = 7;
/// The wall north of that gate.
const WEST_WALL: u8 = 6;

pub fn plot(net: &Network) -> Plot {
    let map = net.server.world().resource::<Map>();
    map.plot.expect("the map has a plot")
}

pub fn territory(app: &App) -> &Territory {
    app.world().resource::<Territory>()
}

pub fn leader(id: GuildId) -> Guild {
    Guild {
        id,
        rank: GuildRank::Leader,
    }
}

/// Makes a character the leader of a guild, as the chat command of the test does.
pub fn lead(net: &mut Network, id: u64, guild: GuildId) {
    let mut guilds = net.server.world_mut().resource_mut::<Guilds>();
    guilds.0.insert(id, leader(guild));
    net.until("the guild is worn", |net| {
        net.on_server::<Guild>(id) == Some(leader(guild))
    });
}

/// Changes the bag on the server.
fn change_bag(net: &mut Network, id: u64, change: impl FnOnce(&mut Inventory) -> bool) {
    let player = find(&mut net.server, id).expect("in the world");
    let mut bag = net.server.world_mut().get_mut::<Inventory>(player).unwrap();
    assert!(change(&mut bag));
}

pub fn give(net: &mut Network, id: u64, item: Item) {
    change_bag(net, id, |bag| bag.add(item));
}

/// Whether two maps are the same on the whole clearing.
pub fn same_ground(server: &App, person: &App, plot: Plot) -> bool {
    let server = server.world().resource::<Map>();
    let person = person.world().resource::<Map>();
    let core = plot.core_tile();
    (-CLEARING..=CLEARING)
        .flat_map(|x| (-CLEARING..=CLEARING).map(move |y| core + IVec2::new(x, y)))
        .all(|at| server.tile(at) == person.tile(at))
}

/// Whether a person knows the territory and its walls as the server does. Only
/// the clocks may differ.
pub fn follows(net: &Network, person: usize) -> bool {
    let app = &net.people[person].0;
    !territory(&net.server).is_news_after(territory(app))
        && same_ground(&net.server, app, plot(net))
}

pub fn all_follow(net: &mut Network) {
    net.until("every screen has the territory of the server", |net| {
        (0..net.people.len()).all(|person| follows(net, person))
    });
}

/// Puts whole pieces on every slot, without paying for them.
pub fn raise_all(net: &mut Network) {
    let mut territory = net.server.world_mut().resource_mut::<Territory>();
    for slot in 0..SLOTS as u8 {
        assert!(territory.build(slot));
    }
}

/// The decisive round with a broken core, without waiting for the first one.
pub fn break_core(net: &mut Network) {
    let mut territory = net.server.world_mut().resource_mut::<Territory>();
    territory.phase = Phase::Decisive {
        attacker: ATTACKERS,
        left: DECISIVE,
    };
    territory.core = 0.0;
}

/// Raises the banner that a person carries, on their own screen.
pub fn raise_banner(net: &mut Network, person: usize) {
    let id = net.people[person].own_id();
    net.people[person].order(PlayerCommand::RaiseBanner);
    net.until("the banner is up", |net| {
        net.on_server::<Banner>(id).is_some()
    });
}

/// A person next to the broken core claims it, until the territory is theirs.
/// Only the last moment of the claim is waited for.
pub fn conquer(net: &mut Network, person: usize) {
    let id = net.people[person].own_id();
    net.people[person].order(PlayerCommand::Claim);
    net.until("the claim begins", |net| {
        net.on_server::<Claiming>(id).is_some()
    });
    let player = find(&mut net.server, id).unwrap();
    let world = net.server.world_mut();
    let mut claim = world.get_mut::<Claiming>(player).unwrap();
    claim.elapsed = CLAIM_TIME - 0.5;
    net.until("the territory changes hands", |net| {
        territory(&net.server).owner == ATTACKERS
    });
}

/// Waits for a character to get somewhere, walking there on their own.
fn walk(net: &mut Network, person: usize, goal: Vec2) {
    let id = net.people[person].own_id();
    net.people[person].order(PlayerCommand::MoveTo(goal));
    net.until("the character arrives", |net| {
        net.on_server::<Position>(id)
            .is_some_and(|at| at.0.distance(goal) < 0.3)
    });
}

#[test]
fn a_wall_and_its_breach_are_the_same_for_everybody() {
    let mut net = Network::with_plot(|_| {});
    let plot = plot(&net);
    let outside = plot.center + Vec2::new(-10.0, -4.0);
    let inside = plot.center + Vec2::new(-4.0, -4.0);
    let defender = net.join(1, plot.center + Vec2::new(-10.0, 4.0));
    let attacker = net.join(2, outside);
    lead(&mut net, 1, DEFENDERS);
    lead(&mut net, 2, ATTACKERS);

    // The whole perimeter, or there would be a way around.
    give(&mut net, 1, Item::stack(ItemId::Limestone, 50));
    give(&mut net, 1, Item::stack(ItemId::LightWood, 10));
    for slot in 0..SLOTS as u8 {
        net.people[defender].order(PlayerCommand::Build(slot));
    }
    net.until("every piece stands", |net| {
        territory(&net.server).pieces.iter().all(Option::is_some)
    });
    all_follow(&mut net);
    let apps = [&net.server, &net.people[0].0, &net.people[1].0];
    for app in apps {
        let map = app.world().resource::<Map>();
        let is_wall = |at| map.tile(at).is_some_and(|tile| tile.is_wall());
        assert!((0..SLOTS).all(|slot| plot.tiles(slot).all(is_wall)));
        assert!(!is_line_clear(map, outside, inside));
    }

    net.people[attacker].order(PlayerCommand::MoveTo(inside));
    net.seconds(3.0);
    let stopped = net.on_server::<Position>(2).unwrap().0;
    assert!(stopped.x < plot.center.x - 7.0, "{stopped}");

    // The breach round, with a wall that one blow brings down.
    let mut state = net.server.world_mut().resource_mut::<Territory>();
    state.phase = Phase::Breach {
        attacker: ATTACKERS,
        left: BREACH,
    };
    state.pieces[usize::from(WEST_WALL)] = Some(10.0);
    let tool = Place::Equipped(Slot::Tool);
    change_bag(&mut net, 2, |bag| bag.put(tool, Item::new(ItemId::Mallet)));
    all_follow(&mut net);
    net.until("the mallet is in the hand", |net| {
        let me = net.people[attacker].me().unwrap();
        let bag = net.people[attacker].get::<Inventory>(me);
        bag.is_some_and(|bag| bag.tool() == Some(ItemId::Mallet))
    });
    let wall = StructureRef::Piece(WEST_WALL);
    net.people[attacker].order(PlayerCommand::Strike(wall));
    net.until("the wall falls", |net| {
        territory(&net.server).pieces[usize::from(WEST_WALL)].is_none()
    });
    all_follow(&mut net);
    let apps = [&net.server, &net.people[0].0, &net.people[1].0];
    for app in apps {
        let map = app.world().resource::<Map>();
        let mut tiles = plot.tiles(usize::from(WEST_WALL));
        assert!(tiles.all(|at| map.is_walkable(at)));
        assert!(is_line_clear(map, outside, inside));
    }

    // Both sides go through the gap.
    walk(&mut net, attacker, inside);
    net.place(1, outside);
    walk(&mut net, defender, inside + Vec2::Y);
    net.until("each sees the other inside", |net| {
        let sees = |net: &mut Network, person: usize, id| {
            let at = net.people[person].position(id);
            at.is_some_and(|at| at.x > plot.center.x - 7.0)
        };
        sees(net, defender, 2) && sees(net, attacker, 1)
    });

    // Who joins now finds the broken base.
    let late = net.join(3, START);
    all_follow(&mut net);
    let seen = territory(&net.people[late].0);
    assert_eq!(seen.pieces, territory(&net.server).pieces);
    assert_eq!(seen.pieces[usize::from(WEST_WALL)], None);
    assert_eq!(seen.pieces.iter().flatten().count(), SLOTS - 1);
    assert!(matches!(seen.phase, Phase::Breach { .. }));
    assert!(same_ground(&net.server, &net.people[late].0, plot));
}

#[test]
fn a_conquest_changes_the_gates_and_costs_one_banner() {
    let mut net = Network::with_plot(|_| {});
    let plot = plot(&net);
    let outside = plot.center + Vec2::new(-10.0, 0.0);
    let defender = net.join(1, plot.center + Vec2::new(-10.0, 4.0));
    let attacker = net.join(2, plot.center - Vec2::X * 1.5);
    lead(&mut net, 1, DEFENDERS);
    lead(&mut net, 2, ATTACKERS);
    raise_all(&mut net);
    break_core(&mut net);
    for (person, id) in [(defender, 1), (attacker, 2)] {
        give(&mut net, id, Item::new(ItemId::FieldBanner));
        net.until("the banner is in the bag", |net| {
            let me = net.people[person].me().unwrap();
            let bag = net.people[person].get::<Inventory>(me);
            bag.is_some_and(|bag| bag.count(ItemId::FieldBanner) == 1)
        });
        raise_banner(&mut net, person);
    }

    // Guilds and banners of others are on the screen.
    net.until("each sees guild and banner of the other", |net| {
        [(defender, 2, ATTACKERS), (attacker, 1, DEFENDERS)]
            .into_iter()
            .all(|(person, id, guild)| {
                net.people[person].player(id).is_some_and(|other| {
                    let person = &net.people[person];
                    person.get::<Guild>(other) == Some(&leader(guild))
                        && person.get::<Banner>(other).is_some()
                })
            })
    });

    conquer(&mut net, attacker);
    all_follow(&mut net);
    for person in [defender, attacker] {
        let seen = territory(&net.people[person].0);
        assert_eq!(
            (seen.owner, seen.core, seen.phase),
            (ATTACKERS, CORE_HEALTH, Phase::Peace)
        );
        assert!(seen.pieces.iter().all(Option::is_some));
    }

    // Only the claimant paid, as their own screen shows.
    net.until("one banner is gone", |net| {
        [(attacker, 2, 0, false), (defender, 1, 1, true)]
            .into_iter()
            .all(|(person, id, count, is_up)| {
                let me = net.people[person].player(id).unwrap();
                let person = &net.people[person];
                let bag = person.get::<Inventory>(me).unwrap();
                bag.count(ItemId::FieldBanner) == count
                    && person.get::<Banner>(me).is_some() == is_up
            })
    });
    net.until("the others see the same banners", |net| {
        let gone = net.people[defender].player(2).unwrap();
        let kept = net.people[attacker].player(1).unwrap();
        net.people[defender].get::<Banner>(gone).is_none()
            && net.people[attacker].get::<Banner>(kept).is_some()
    });

    // The gate opens for the new owner only, who is inside.
    let column = plot.center.x - 7.0;
    net.people[attacker].order(PlayerCommand::PassGate(WEST_GATE));
    net.until("the new owner goes out", |net| {
        net.on_server::<Position>(2).unwrap().0.x < column - 0.5
    });
    net.people[attacker].order(PlayerCommand::PassGate(WEST_GATE));
    net.until("the new owner comes back in", |net| {
        net.on_server::<Position>(2).unwrap().0.x > column + 0.5
    });
    net.place(1, outside);
    net.people[defender].order(PlayerCommand::PassGate(WEST_GATE));
    net.seconds(2.0);
    let refused = net.on_server::<Position>(1).unwrap().0;
    assert!(refused.x < column, "{refused}");
}
