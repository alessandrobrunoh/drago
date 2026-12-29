//! The siege of the territory: building, the two rounds, banners and the claim.

mod common;

use bevy::prelude::*;
use common::{ARENA, Game, START};
use drago_rules::{
    GameSet,
    actors::{
        ActorKind, Mover, Player, Position,
        player::{Order, PlayerCommand},
    },
    combat::{
        definition::Side,
        fight::Blow,
        spells::{SpellId, StatusId},
        stats::{Sheet, Stat},
        status::Statuses,
    },
    config::TICKS_PER_SECOND,
    items::{
        catalog::{ItemId, Slot},
        inventory::{Item, Place},
        sack::SackContent,
    },
    siege::{
        BLOW_EVERY, Banner, CLAIM_TIME, Claiming, Side as SiegeSide, SideId, SideRank, Sides, Phase, Plot,
        Striking, StructureRef, Territory, TerritoryChanges,
    },
    social::SocialCommand,
    world::{
        grid::{Map, tile_center, tile_of},
        pathfinding::{find_path, is_line_clear},
        territory::{BREACH, CORE_HEALTH, DECISIVE, INTERVAL, PREPARATION, SLOTS},
    },
};

const DEFENDERS: SideId = SideId::Wolves;
const ATTACKERS: SideId = SideId::Ravens;
const TOOL: Place = Place::Equipped(Slot::Tool);
/// Slot of the gate on the west side.
const WEST_GATE: u8 = 7;
const WEST_WALL: StructureRef = StructureRef::Piece(6);

struct Siege {
    game: Game,
    plot: Plot,
    defender: Entity,
    attacker: Entity,
}

impl Siege {
    /// The leader of each guild, outside the west side.
    fn new() -> Self {
        let mut game = Game::on(Map::open_with_plot(START, ARENA));
        let plot = game.resource::<Map>().plot.expect("the map has a plot");
        let defender = game.player();
        game.place(defender, plot.center + Vec2::new(-10.0, 4.0));
        let attacker = game.guest(1, plot.center + Vec2::new(-10.0, 0.0));
        let mut siege = Self {
            game,
            plot,
            defender,
            attacker,
        };
        siege.join(defender, DEFENDERS, SideRank::Leader);
        siege.join(attacker, ATTACKERS, SideRank::Leader);
        siege
    }

    fn join(&mut self, player: Entity, id: SideId, rank: SideRank) {
        let number = self.game.get::<Player>(player).id;
        let mut sides = self.game.resource_mut::<Sides>();
        sides.0.insert(number, SiegeSide { id, rank });
        self.game.steps(1);
    }

    fn give(&mut self, player: Entity, item: ItemId, count: u8) {
        assert!(self.game.inventory(player).add(Item::stack(item, count)));
    }

    /// As a player would: the tool goes in the bag, then takes the place of
    /// the one in hand.
    fn equip(&mut self, player: Entity, tool: ItemId) {
        let mut inventory = self.game.inventory(player);
        let place = inventory.first_free().expect("room in the bag");
        assert!(inventory.put(place, Item::new(tool)));
        assert!(inventory.swap(place, TOOL, None));
        assert_eq!(inventory.tool(), Some(tool));
    }

    fn count(&mut self, player: Entity, item: ItemId) -> u32 {
        self.game.inventory(player).count(item)
    }

    fn send(&mut self, player: Entity, command: PlayerCommand) {
        self.game.command_from(player, command);
        self.game.steps(2);
    }

    fn territory(&self) -> Territory {
        self.game.resource::<Territory>().clone()
    }

    fn map(&self) -> &Map {
        self.game.resource::<Map>()
    }

    fn set_phase(&mut self, phase: Phase) {
        self.game.resource_mut::<Territory>().phase = phase;
    }

    /// Puts whole pieces on some slots, without paying for them.
    fn raise(&mut self, slots: &[u8]) {
        for &slot in slots {
            assert!(self.game.resource_mut::<Territory>().build(slot));
        }
        self.game.steps(2);
    }

    /// West of the middle of the west side, or of one of its walls.
    fn outside(&self, row: f32) -> Vec2 {
        self.plot.center + Vec2::new(-8.0, row)
    }

    /// Steps until something is true.
    fn until(&mut self, seconds: f32, is_done: impl Fn(&Self) -> bool) {
        for _ in 0..(f64::from(seconds) * TICKS_PER_SECOND) as usize {
            if is_done(self) {
                return;
            }
            self.game.steps(1);
            // Every change of the pieces is in the map in the same step.
            let map = self.game.resource::<Map>();
            assert!(self.game.resource::<Territory>().is_raised(self.plot, map));
        }
        assert!(is_done(self), "not after {seconds} seconds");
    }

    /// The decisive round with a broken core, the attacker next to it with a
    /// banner raised.
    fn broken() -> Self {
        let mut siege = Self::new();
        let attacker = siege.attacker;
        siege.set_phase(Phase::Decisive {
            attacker: ATTACKERS,
            left: DECISIVE,
        });
        siege.game.resource_mut::<Territory>().core = 0.0;
        siege.give(attacker, ItemId::FieldBanner, 2);
        siege
            .game
            .place(attacker, siege.plot.center - Vec2::X * 1.5);
        siege.send(attacker, PlayerCommand::RaiseBanner);
        siege
    }

    fn claim(&mut self) {
        let attacker = self.attacker;
        self.send(attacker, PlayerCommand::Claim);
        assert!(self.game.has::<Claiming>(attacker));
    }

    fn assert_not_claimed(&mut self) {
        let attacker = self.attacker;
        assert_eq!(self.territory().owner, DEFENDERS);
        assert_eq!(self.count(attacker, ItemId::FieldBanner), 2);
    }
}

fn levels(game: &Game, player: Entity) -> u8 {
    game.get::<Statuses>(player)
        .level_of(StatusId::Bannered.def())
}

#[test]
fn two_rounds_take_the_territory() {
    let mut siege = Siege::new();
    let (defender, attacker) = (siege.defender, siege.attacker);
    siege.give(defender, ItemId::Limestone, 50);
    siege.give(defender, ItemId::LightWood, 10);
    for slot in 0..SLOTS as u8 {
        siege.send(defender, PlayerCommand::Build(slot));
    }
    assert!(siege.territory().pieces.iter().all(Option::is_some));
    assert_eq!(siege.count(defender, ItemId::Limestone), 0);
    assert_eq!(siege.count(defender, ItemId::LightWood), 0);
    assert!(siege.game.resource_mut::<TerritoryChanges>().take());

    siege.give(attacker, ItemId::FieldBanner, 1);
    siege.send(attacker, PlayerCommand::DeclareSiege);
    assert!(matches!(siege.territory().phase, Phase::Preparation { .. }));
    assert_eq!(siege.count(attacker, ItemId::FieldBanner), 1);
    siege.until(PREPARATION + 1.0, |it| {
        matches!(it.territory().phase, Phase::Breach { .. })
    });

    siege.equip(attacker, ItemId::Mallet);
    let gate = StructureRef::Piece(WEST_GATE);
    siege.send(attacker, PlayerCommand::Strike(gate));
    siege.until(40.0, |it| {
        it.territory().pieces[usize::from(WEST_GATE)].is_none()
    });
    assert!(siege.game.resource_mut::<TerritoryChanges>().take());

    let near_core = siege.plot.center - Vec2::X * 2.0;
    siege.send(attacker, PlayerCommand::MoveTo(near_core));
    siege.until(10.0, |it| {
        matches!(it.territory().phase, Phase::Interval { .. })
    });
    assert_eq!(siege.territory().owner, DEFENDERS);
    siege.until(INTERVAL + 1.0, |it| {
        matches!(it.territory().phase, Phase::Decisive { .. })
    });
    assert_eq!(siege.territory().core, CORE_HEALTH);

    siege.equip(attacker, ItemId::Pickaxe);
    siege.send(attacker, PlayerCommand::Strike(StructureRef::Core));
    siege.until(60.0, |it| it.territory().core <= 0.0);

    let pieces = siege.territory().pieces;
    siege.send(attacker, PlayerCommand::RaiseBanner);
    siege.claim();
    siege.game.resource_mut::<TerritoryChanges>().take();
    siege.until(CLAIM_TIME + 1.0, |it| it.territory().owner == ATTACKERS);
    let territory = siege.territory();
    assert_eq!(
        (territory.phase, territory.core, territory.pieces),
        (Phase::Peace, CORE_HEALTH, pieces)
    );
    assert_eq!(siege.count(attacker, ItemId::FieldBanner), 0);
    assert!(siege.game.resource_mut::<TerritoryChanges>().take());
    siege.game.steps(2);
    assert!(!siege.game.has::<Banner>(attacker));
    assert_eq!(levels(&siege.game, attacker), 0);
}

#[test]
fn a_failed_breach_ends_the_siege() {
    let mut siege = Siege::new();
    let (defender, attacker) = (siege.defender, siege.attacker);
    siege.raise(&[6, WEST_GATE]);
    siege.give(attacker, ItemId::FieldBanner, 1);
    siege.send(attacker, PlayerCommand::DeclareSiege);
    siege.until(PREPARATION + 1.0, |it| {
        matches!(it.territory().phase, Phase::Breach { .. })
    });
    siege.game.resource_mut::<TerritoryChanges>().take();
    let pieces = siege.territory().pieces;
    siege.set_phase(Phase::Breach {
        attacker: ATTACKERS,
        left: 0.5,
    });
    siege.until(1.0, |it| it.territory().phase == Phase::Peace);
    let territory = siege.territory();
    assert_eq!((territory.owner, territory.pieces), (DEFENDERS, pieces));
    assert!(siege.game.resource_mut::<TerritoryChanges>().take());
    // The clock of the whole round, as declared.
    assert_eq!(BREACH, 300.0);
    // Nothing of round two happens.
    siege.send(defender, PlayerCommand::Build(0));
    assert_eq!(siege.territory().phase, Phase::Peace);
}

#[test]
fn a_timeout_in_the_decisive_round_keeps_the_owner_and_the_banner() {
    let mut siege = Siege::broken();
    siege.claim();
    siege.set_phase(Phase::Decisive {
        attacker: ATTACKERS,
        left: 1.0,
    });
    siege.until(2.0, |it| it.territory().phase == Phase::Peace);
    assert_eq!(siege.territory().core, CORE_HEALTH);
    siege.game.steps(2);
    assert!(!siege.game.has::<Claiming>(siege.attacker));
    siege.assert_not_claimed();
}

/// Puts the claim so close to its end that the next step finishes it.
fn almost_claimed(siege: &mut Siege) {
    let attacker = siege.attacker;
    siege.game.set(
        attacker,
        Claiming {
            elapsed: CLAIM_TIME - 0.001,
        },
    );
}

#[test]
fn a_claim_beats_the_end_of_the_time_in_the_same_step() {
    let mut siege = Siege::broken();
    siege.claim();
    almost_claimed(&mut siege);
    siege.set_phase(Phase::Decisive {
        attacker: ATTACKERS,
        left: 0.001,
    });
    siege.game.steps(1);
    assert_eq!(siege.territory().owner, ATTACKERS);
}

#[test]
fn a_blow_beats_the_end_of_a_claim_in_the_same_step() {
    let mut siege = Siege::broken();
    siege.claim();
    almost_claimed(&mut siege);
    let (author, target) = (siege.defender, siege.attacker);
    // Landed where blows land: a claim run before the combat would not see it.
    let land = move |mut blows: MessageWriter<Blow>| {
        blows.write(Blow {
            author,
            target,
            side: Side::Hostile,
            lost: 1.0,
            restored: 0.0,
            threat: 0.0,
        });
    };
    siege
        .game
        .app
        .add_systems(FixedUpdate, land.in_set(GameSet::Combat));
    siege.game.steps(1);
    assert!(!siege.game.has::<Claiming>(target));
    siege.assert_not_claimed();
}

#[test]
fn building_is_refused() {
    let mut siege = Siege::new();
    let (defender, attacker) = (siege.defender, siege.attacker);
    let recruit = siege
        .game
        .guest(2, siege.plot.center + Vec2::new(-10.0, -4.0));
    siege.join(recruit, DEFENDERS, SideRank::Recruit);
    for player in [defender, attacker, recruit] {
        siege.give(player, ItemId::Limestone, 20);
    }
    let refused = |siege: &mut Siege, player, slot| {
        let before = siege.territory().pieces;
        let stone = siege.count(player, ItemId::Limestone);
        siege.send(player, PlayerCommand::Build(slot));
        assert_eq!(siege.territory().pieces, before);
        assert_eq!(siege.count(player, ItemId::Limestone), stone);
    };
    // Another guild, another rank, a slot that does not exist.
    refused(&mut siege, attacker, 0);
    refused(&mut siege, recruit, 0);
    refused(&mut siege, defender, SLOTS as u8);
    refused(&mut siege, defender, u8::MAX);
    // A gate takes wood.
    refused(&mut siege, defender, WEST_GATE);
    // Too far from the plot.
    let home = siege.game.get::<Position>(defender).0;
    siege.game.place(defender, START);
    refused(&mut siege, defender, 0);
    siege.game.place(defender, home);
    // Somebody stands where the wall would be, or right against it.
    let tile = siege.plot.tiles(0).next().expect("a tile");
    for spot in [tile_center(tile), tile_center(tile) - Vec2::Y * 0.7] {
        siege.game.place(attacker, spot);
        refused(&mut siege, defender, 0);
    }
    siege.game.place(attacker, siege.outside(0.0));
    for phase in [
        Phase::Breach {
            attacker: ATTACKERS,
            left: BREACH,
        },
        Phase::Interval {
            attacker: ATTACKERS,
            left: INTERVAL,
        },
        Phase::Decisive {
            attacker: ATTACKERS,
            left: DECISIVE,
        },
    ] {
        siege.set_phase(phase);
        refused(&mut siege, defender, 0);
    }
    siege.set_phase(Phase::Preparation {
        attacker: ATTACKERS,
        left: PREPARATION,
    });
    siege.send(defender, PlayerCommand::Build(0));
    assert!(siege.territory().pieces[0].is_some());
    assert_eq!(siege.count(defender, ItemId::Limestone), 15);
    // Taken.
    refused(&mut siege, defender, 0);
    // Not enough materials.
    assert!(siege.game.inventory(defender).take(ItemId::Limestone, 11));
    refused(&mut siege, defender, 1);
}

#[test]
fn wrong_tool_guild_or_phase_do_no_damage() {
    let mut siege = Siege::new();
    let (defender, attacker) = (siege.defender, siege.attacker);
    siege.raise(&[6]);
    siege.game.place(attacker, siege.outside(-4.0));
    siege.game.place(defender, siege.outside(-3.0));
    let breach = Phase::Breach {
        attacker: ATTACKERS,
        left: BREACH,
    };
    let preparation = Phase::Preparation {
        attacker: ATTACKERS,
        left: PREPARATION,
    };
    let harmless = |siege: &mut Siege, player, phase, target| {
        siege.set_phase(phase);
        let before = siege.territory();
        siege.send(player, PlayerCommand::Strike(target));
        siege.game.seconds(3.0);
        let after = siege.territory();
        assert_eq!((after.pieces, after.core), (before.pieces, before.core));
        assert!(!siege.game.has::<Striking>(player));
        assert_eq!(siege.game.get::<Order>(player), Order::None);
    };
    // Without a tool, with the wrong one, or before and between the rounds.
    harmless(&mut siege, attacker, breach, WEST_WALL);
    siege.equip(attacker, ItemId::Pickaxe);
    harmless(&mut siege, attacker, breach, WEST_WALL);
    siege.equip(attacker, ItemId::Mallet);
    harmless(&mut siege, attacker, Phase::Peace, WEST_WALL);
    harmless(&mut siege, attacker, preparation, WEST_WALL);
    harmless(&mut siege, attacker, breach, StructureRef::Piece(0));
    harmless(&mut siege, attacker, breach, StructureRef::Piece(200));
    // The defenders.
    siege.equip(defender, ItemId::Mallet);
    harmless(&mut siege, defender, breach, WEST_WALL);
    // The core in the first round, or with a mallet.
    siege
        .game
        .place(attacker, siege.plot.center - Vec2::X * 1.5);
    siege.equip(attacker, ItemId::Pickaxe);
    siege.set_phase(breach);
    siege.send(attacker, PlayerCommand::Strike(StructureRef::Core));
    assert_eq!(siege.territory().core, CORE_HEALTH);
    siege.equip(attacker, ItemId::Mallet);
    harmless(
        &mut siege,
        attacker,
        Phase::Decisive {
            attacker: ATTACKERS,
            left: DECISIVE,
        },
        StructureRef::Core,
    );
}

#[test]
fn a_wall_stops_walking_until_it_falls() {
    let mut siege = Siege::new();
    let attacker = siege.attacker;
    let inside = siege.plot.center + Vec2::new(-4.0, -4.0);
    let outside = siege.plot.center + Vec2::new(-10.0, -4.0);
    siege.game.place(attacker, outside);
    siege.raise(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]);
    assert!(!is_line_clear(siege.map(), outside, inside));
    assert!(find_path(siege.map(), outside, inside).last() != Some(&inside));
    siege.send(attacker, PlayerCommand::MoveTo(inside));
    siege.game.seconds(3.0);
    let stopped = siege.game.get::<Position>(attacker).0;
    assert!(stopped.x < siege.plot.center.x - 7.0, "{stopped}");

    siege.set_phase(Phase::Breach {
        attacker: ATTACKERS,
        left: BREACH,
    });
    siege.equip(attacker, ItemId::Mallet);
    siege.game.resource_mut::<Territory>().pieces[6] = Some(10.0);
    siege.send(attacker, PlayerCommand::Strike(WEST_WALL));
    // `until` checks the map at every step.
    siege.until(5.0, |it| it.territory().pieces[6].is_none());
    assert!(!siege.game.has::<Striking>(attacker));
    assert!(siege.plot.tiles(6).all(|at| siege.map().is_walkable(at)));
    let from = siege.game.get::<Position>(attacker).0;
    assert_eq!(find_path(siege.map(), from, inside).last(), Some(&inside));
    assert!(is_line_clear(siege.map(), outside, inside));
}

#[test]
fn a_new_wall_stops_who_was_walking_through() {
    let mut siege = Siege::new();
    let (defender, attacker) = (siege.defender, siege.attacker);
    let from = siege.plot.center + Vec2::new(-11.0, -4.0);
    siege.game.place(attacker, from);
    siege.send(
        attacker,
        PlayerCommand::MoveTo(siege.plot.center + Vec2::new(-4.0, -4.0)),
    );
    assert!(siege.game.get::<Mover>(attacker).is_moving());
    siege.give(defender, ItemId::Limestone, 5);
    siege.send(defender, PlayerCommand::Build(6));
    assert!(siege.territory().pieces[6].is_some());
    siege.game.seconds(3.0);
    let end = siege.game.get::<Position>(attacker).0;
    assert!(end.x < siege.plot.center.x - 7.0, "{end}");
    // Who comes back inside a wall is moved out of it.
    let tile = siege.plot.tiles(6).next().expect("a tile");
    siege.game.place(attacker, tile_center(tile));
    siege.game.steps(2);
    let free = siege.game.get::<Position>(attacker).0;
    assert!(siege.map().is_walkable(tile_of(free)), "{free}");
}

#[test]
fn only_the_owners_pass_a_gate() {
    let mut siege = Siege::new();
    let (defender, attacker) = (siege.defender, siege.attacker);
    siege.raise(&[6, WEST_GATE, 8]);
    let column = siege.plot.center.x - 7.0;
    let start = siege.outside(0.0);
    let pass = |siege: &mut Siege, player: Entity| {
        siege
            .game
            .place(player, siege.plot.center + Vec2::new(-10.0, 0.0));
        siege.send(player, PlayerCommand::PassGate(WEST_GATE));
        siege.game.seconds(2.0);
        siege.game.get::<Position>(player).0
    };
    assert!(pass(&mut siege, attacker).x < column);
    let inside = pass(&mut siege, defender);
    assert!(inside.x > column, "{inside}");
    assert_eq!(siege.map().tile_at(start).map(|t| t.is_wall()), Some(false));
    // And back.
    siege.send(defender, PlayerCommand::PassGate(WEST_GATE));
    siege.game.seconds(1.0);
    assert!(siege.game.get::<Position>(defender).0.x < column);

    // The gate changes hands with the conquest.
    let mut territory = siege.game.resource_mut::<Territory>();
    territory.owner = ATTACKERS;
    assert!(pass(&mut siege, attacker).x > column);
    assert!(pass(&mut siege, defender).x < column);
}

#[test]
fn banners_give_up_to_three_levels() {
    let mut siege = Siege::new();
    let attacker = siege.attacker;
    let spot = siege.game.get::<Position>(attacker).0;
    let mut carriers = Vec::new();
    for number in 0..5_u64 {
        let guest = siege
            .game
            .guest(10 + number, spot + Vec2::Y * number as f32 * 0.1);
        siege.join(guest, ATTACKERS, SideRank::Recruit);
        siege.give(guest, ItemId::FieldBanner, 1);
        carriers.push(guest);
    }
    assert_eq!(levels(&siege.game, attacker), 0);
    for (raised, expected) in [(1, 1), (3, 3), (5, 3)] {
        for &carrier in &carriers[..raised] {
            if !siege.game.has::<Banner>(carrier) {
                siege.send(carrier, PlayerCommand::RaiseBanner);
            }
        }
        assert_eq!(levels(&siege.game, attacker), expected, "{raised}");
        assert_eq!(levels(&siege.game, carriers[0]), expected);
    }
    // The other guild gets nothing.
    assert_eq!(levels(&siege.game, siege.defender), 0);
    siege.game.place(attacker, spot - Vec2::X * 8.5);
    siege.game.steps(2);
    assert_eq!(levels(&siege.game, attacker), 0);
    siege.game.place(attacker, spot - Vec2::X * 7.0);
    siege.game.steps(2);
    assert_eq!(levels(&siege.game, attacker), 3);
    // Out of the bag, dead or lowered: the banner ends.
    assert!(
        siege
            .game
            .inventory(carriers[0])
            .take(ItemId::FieldBanner, 1)
    );
    siege.game.slay(carriers[1]);
    siege.send(carriers[2], PlayerCommand::RaiseBanner);
    siege.send(carriers[3], PlayerCommand::RaiseBanner);
    for &carrier in &carriers[..4] {
        assert!(!siege.game.has::<Banner>(carrier));
    }
    assert_eq!(levels(&siege.game, attacker), 1);
}

/// Steps until a blow takes something from the wall, and how much it took.
fn next_blow(siege: &mut Siege) -> (u32, f32) {
    let health = |siege: &Siege| siege.territory().pieces[6].expect("standing");
    let before = health(siege);
    let mut steps = 0;
    while health(siege) == before {
        siege.game.steps(1);
        steps += 1;
        assert!(steps < 200);
    }
    (steps, before - health(siege))
}

#[test]
fn attack_speed_changes_the_time_between_blows_only() {
    for (banners, factor) in [(0_u8, 1.0), (1, 1.1), (3, 1.3)] {
        let mut siege = Siege::new();
        let attacker = siege.attacker;
        siege.raise(&[6]);
        siege.set_phase(Phase::Breach {
            attacker: ATTACKERS,
            left: BREACH,
        });
        let spot = siege.outside(-4.0);
        siege.game.place(attacker, spot);
        siege.equip(attacker, ItemId::Mallet);
        let mut carriers = vec![attacker];
        for number in 1..u64::from(banners) {
            let guest = siege
                .game
                .guest(10 + number, spot - Vec2::X * number as f32);
            siege.join(guest, ATTACKERS, SideRank::Recruit);
            carriers.push(guest);
        }
        for &carrier in &carriers[..usize::from(banners)] {
            siege.give(carrier, ItemId::FieldBanner, 1);
            siege.send(carrier, PlayerCommand::RaiseBanner);
        }
        assert_eq!(levels(&siege.game, attacker), banners);
        siege
            .game
            .command_from(attacker, PlayerCommand::Strike(WEST_WALL));
        assert_eq!(next_blow(&mut siege).1, 10.0);
        // Their own speed, with what they wear, and on top of it the banners.
        let own = siege.game.get::<Sheet>(attacker).0.attack_speed;
        let statuses = siege.game.get::<Statuses>(attacker);
        let total = Stat::AttackSpeed.now(&siege.game.get::<Sheet>(attacker), &statuses);
        assert!((total / own - factor).abs() < 1e-4, "{total} over {own}");
        let expected = f64::from(BLOW_EVERY) * TICKS_PER_SECOND / f64::from(total);
        for _ in 0..3 {
            let (steps, damage) = next_blow(&mut siege);
            assert_eq!(damage, 10.0);
            assert!(
                (f64::from(steps) - expected).abs() <= 1.0,
                "{steps} steps at speed {total}"
            );
        }
    }
}

#[test]
fn a_borrowed_aura_does_not_claim() {
    let mut siege = Siege::broken();
    let attacker = siege.attacker;
    let second = siege.game.guest(2, siege.plot.center + Vec2::X * 1.5);
    siege.join(second, ATTACKERS, SideRank::Leader);
    siege.give(second, ItemId::FieldBanner, 1);
    assert!(levels(&siege.game, second) > 0);
    siege.send(second, PlayerCommand::Claim);
    assert!(!siege.game.has::<Claiming>(second));
    // Nor does a recruit with a banner of their own, or a claim from far away
    // before arriving.
    let recruit = siege.game.guest(3, siege.plot.center + Vec2::Y * 1.5);
    siege.join(recruit, ATTACKERS, SideRank::Recruit);
    siege.give(recruit, ItemId::FieldBanner, 1);
    siege.send(recruit, PlayerCommand::RaiseBanner);
    siege.send(recruit, PlayerCommand::Claim);
    assert!(!siege.game.has::<Claiming>(recruit));
    siege
        .game
        .place(attacker, siege.plot.center - Vec2::X * 5.0);
    siege.send(attacker, PlayerCommand::Claim);
    assert!(!siege.game.has::<Claiming>(attacker));
    siege.until(3.0, |it| it.game.has::<Claiming>(attacker));
}

/// Banners lying in the sacks on the ground.
fn sacked_banners(game: &mut Game) -> u32 {
    let world = game.app.world_mut();
    let mut sacks = world.query::<&SackContent>();
    sacks
        .iter(world)
        .flat_map(|sack| sack.items())
        .filter(|item| item.id == ItemId::FieldBanner)
        .map(|item| u32::from(item.count))
        .sum()
}

#[test]
fn a_claim_is_interrupted_without_consuming_anything() {
    let claiming = || {
        let mut siege = Siege::broken();
        siege.claim();
        siege.game.seconds(5.0);
        siege
    };
    let interrupted = |interrupt: &dyn Fn(&mut Siege)| {
        let mut siege = claiming();
        interrupt(&mut siege);
        siege.game.steps(2);
        assert!(!siege.game.has::<Claiming>(siege.attacker));
        siege.game.seconds(f64::from(CLAIM_TIME));
        siege.assert_not_claimed();
    };
    interrupted(&|siege| {
        let away = siege.plot.center - Vec2::X * 4.0;
        siege.send(siege.attacker, PlayerCommand::MoveTo(away));
    });
    interrupted(&|siege| siege.send(siege.attacker, PlayerCommand::Stop));
    interrupted(&|siege| {
        let (defender, attacker) = (siege.defender, siege.attacker);
        siege.game.hit(defender, SpellId::Slash, &[attacker], 5.0);
    });
    interrupted(&|siege| siege.send(siege.attacker, PlayerCommand::RaiseBanner));
    interrupted(&|siege| {
        let attacker = siege.attacker;
        siege.game.apply(attacker, StatusId::Stunned.def());
    });

    // Death takes the bag too: both banners lie in a sack, none was consumed,
    // and the territory did not change hands.
    let mut siege = claiming();
    let attacker = siege.attacker;
    siege.game.slay(attacker);
    siege.game.steps(2);
    assert!(!siege.game.has::<Claiming>(attacker));
    assert_eq!(siege.count(attacker, ItemId::FieldBanner), 0);
    assert_eq!(sacked_banners(&mut siege.game), 2);
    siege.game.seconds(f64::from(CLAIM_TIME));
    assert_eq!(siege.territory().owner, DEFENDERS);
}

#[test]
fn a_claim_consumes_one_banner_of_one_player() {
    let mut siege = Siege::broken();
    let attacker = siege.attacker;
    siege.raise_damaged();
    let second = siege.game.guest(2, siege.plot.center + Vec2::X * 1.5);
    siege.join(second, ATTACKERS, SideRank::Leader);
    siege.give(second, ItemId::FieldBanner, 2);
    siege.send(second, PlayerCommand::RaiseBanner);
    let pieces = siege.territory().pieces;
    // Both in the same step: the lowest character wins, once.
    siege.game.command_from(attacker, PlayerCommand::Claim);
    siege.game.command_from(second, PlayerCommand::Claim);
    siege.game.steps(2);
    assert!(siege.game.has::<Claiming>(second));
    siege.until(CLAIM_TIME + 1.0, |it| it.territory().owner == ATTACKERS);
    siege.game.seconds(2.0);
    assert_eq!(siege.count(attacker, ItemId::FieldBanner), 1);
    assert_eq!(siege.count(second, ItemId::FieldBanner), 2);
    assert_eq!(siege.territory().pieces, pieces);
    assert!(siege.game.has::<Banner>(second));
    assert!(!siege.game.has::<Claiming>(second));
}

impl Siege {
    /// A piece that was struck and one that is whole, far from the core.
    fn raise_damaged(&mut self) {
        let mut territory = self.game.resource_mut::<Territory>();
        territory.pieces[0] = Some(120.0);
        territory.pieces[5] = Some(300.0);
        self.game.steps(2);
    }
}

#[test]
fn who_leaves_and_comes_back_keeps_the_guild() {
    let mut siege = Siege::new();
    let attacker = siege.attacker;
    let guild = siege.game.get::<SiegeSide>(attacker);
    siege.game.app.world_mut().despawn(attacker);
    siege.game.steps(2);
    let back = siege.game.guest(1, siege.outside(0.0));
    siege.game.steps(2);
    assert_eq!(siege.game.get::<SiegeSide>(back), guild);
}

#[test]
fn the_chat_commands_set_the_test_up() {
    let mut siege = Siege::new();
    let player = siege.defender;
    let say = |siege: &mut Siege, text: &str| {
        siege.game.ask(
            player,
            SocialCommand::Run {
                text: text.to_owned(),
            },
        );
        // The chat takes only a few messages in a short time.
        siege.game.seconds(3.0);
    };
    say(&mut siege, "/assedio corvi recluta");
    let guild = siege.game.get::<SiegeSide>(player);
    assert_eq!((guild.id, guild.rank), (ATTACKERS, SideRank::Recruit));
    say(&mut siege, "/assedio esci");
    assert!(!siege.game.has::<SiegeSide>(player));
    say(&mut siege, "/assedio lupi");
    assert_eq!(siege.game.get::<SiegeSide>(player).rank, SideRank::Leader);
    say(&mut siege, "/assedio kit");
    assert_eq!(siege.count(player, ItemId::Limestone), 40);
    assert_eq!(siege.count(player, ItemId::LightWood), 40);
    assert_eq!(siege.count(player, ItemId::FieldBanner), 1);
    assert_eq!(siege.count(player, ItemId::Mallet), 1);
    assert_eq!(siege.count(player, ItemId::Pickaxe), 1);
    siege.game.place(player, START);
    say(&mut siege, "/assedio vai");
    let position = siege.game.get::<Position>(player).0;
    assert!(siege.plot.contains(position), "{position}");
    siege.send(player, PlayerCommand::Build(0));
    siege.game.resource_mut::<Territory>().owner = ATTACKERS;
    say(&mut siege, "/assedio reset");
    assert_eq!(siege.territory(), Territory::default());
    assert!(siege.plot.tiles(0).all(|at| siege.map().is_walkable(at)));
}

#[test]
fn without_a_plot_nothing_happens() {
    let mut game = Game::new();
    let player = game.player();
    game.resource_mut::<Sides>().0.insert(
        0,
        SiegeSide {
            id: ATTACKERS,
            rank: SideRank::Leader,
        },
    );
    assert!(game.inventory(player).add(Item::new(ItemId::FieldBanner)));
    for command in [
        PlayerCommand::RaiseBanner,
        PlayerCommand::DeclareSiege,
        PlayerCommand::Build(0),
        PlayerCommand::Strike(StructureRef::Core),
        PlayerCommand::PassGate(WEST_GATE),
        PlayerCommand::Claim,
    ] {
        game.command(command);
        game.steps(2);
        assert_eq!(game.get::<Order>(player), Order::None);
    }
    assert!(!game.has::<Banner>(player) && !game.has::<Claiming>(player));
    assert_eq!(*game.resource::<Territory>(), Territory::default());
    let goblin = game.dummy(ActorKind::Goblin, START + Vec2::X * 50.0);
    assert!(!game.has::<SiegeSide>(goblin));
}
