//! The floors of the dungeons: how one goes from a floor to the next, what stays
//! closed until everybody is dead, and how long the maps are.

mod common;

use std::{collections::VecDeque, sync::LazyLock};

use bevy::{
    platform::collections::{HashMap, HashSet},
    prelude::*,
};
use common::{ARENA, Game, START};
use drago_rules::{
    actors::{Actor, ActorKind, Position, enemies::Minion, player::Order},
    combat::{
        damage::{Dead, Shielded},
        fight::InCombat,
        spells::{SpellId, StatusId},
    },
    config::{CHEST_GUARD, SMALL_PIECES, STRAGGLERS},
    dungeons::{
        Belongs, Boss, Closing, Dungeon, DungeonId, Fixture, Inside, Phase, Slot, Storey,
        Stragglers, Using, Way,
    },
    items::{
        chest::{AtChest, DungeonChest},
        pile::GoldPile,
    },
    world::grid::{Map, tile_of},
};

/// Longer than the wait in front of a portal, and than the loading behind it.
const PORTAL: f64 = 3.2;
const LOADING: f64 = 1.7;
/// Longer than the wait in front of the stairs.
const STAIRS: f64 = 1.2;

/// A field with a portal for every copy.
fn portals() -> Game {
    let mut map = Map::open(START, ARENA);
    map.portals = (0..8)
        .flat_map(|x| {
            (0..8).map(move |y| Vec2::new(60.5, 420.5) + Vec2::new(x as f32, y as f32) * 50.0)
        })
        .collect();
    let mut game = Game::on(map);
    game.seconds(1.0);
    game
}

fn slot_of(dungeon: DungeonId) -> Slot {
    let mut slots = Slot::all();
    slots.find(|slot| slot.dungeon() == dungeon).unwrap()
}

fn fixtures(game: &mut Game) -> Vec<(Entity, Fixture, Vec2)> {
    let world = game.app.world_mut();
    let mut query = world.query::<(Entity, &Fixture, &Position)>();
    query
        .iter(world)
        .map(|(entity, fixture, at)| (entity, *fixture, at.0))
        .collect()
}

/// The first way of a kind on a floor.
fn way(game: &mut Game, storey: Storey, wanted: Way) -> Entity {
    fixtures(game)
        .into_iter()
        .find(|(_, fixture, at)| {
            matches!(fixture, Fixture::Passage { way, .. } if *way == wanted)
                && Storey::at(*at) == Some(storey)
        })
        .unwrap_or_else(|| panic!("no {wanted:?} on {storey:?}"))
        .0
}

fn is_open(game: &Game, way: Entity) -> bool {
    matches!(
        game.get::<Fixture>(way),
        Fixture::Passage { is_open: true, .. }
    )
}

/// The player uses something, standing in front of it, for some seconds.
fn use_it(game: &mut Game, player: Entity, what: Entity, seconds: f64) {
    let at = game.get::<Position>(what).0;
    let spot = Storey::at(at).map_or(at + Vec2::X, |storey| storey.beside(at));
    game.place(player, spot);
    game.set(player, Order::Use(what));
    game.seconds(seconds);
}

/// Through the portal of a copy, to its first floor.
fn go_in(game: &mut Game, player: Entity, slot: Slot) -> Vec2 {
    let (portal, _, at) = fixtures(game)
        .into_iter()
        .find(|(_, fixture, _)| *fixture == Fixture::Portal(slot))
        .expect("every copy has a portal");
    use_it(game, player, portal, PORTAL);
    game.seconds(LOADING);
    assert_eq!(floor(game, player), Some(slot.first()));
    at
}

/// The player of the game on the first floor of a new copy.
fn inside(dungeon: DungeonId) -> (Game, Entity, Slot) {
    let mut game = portals();
    let player = game.player();
    let slot = slot_of(dungeon);
    go_in(&mut game, player, slot);
    (game, player, slot)
}

fn floor(game: &Game, player: Entity) -> Option<Storey> {
    Storey::at(game.get::<Position>(player).0)
}

fn copy(game: &mut Game, slot: Slot) -> Dungeon {
    let world = game.app.world_mut();
    let mut dungeons = world.query::<&Dungeon>();
    *dungeons.iter(world).find(|copy| copy.slot == slot).unwrap()
}

/// The small enemies of a floor.
fn enemies(game: &mut Game, storey: Storey) -> Vec<Entity> {
    let world = game.app.world_mut();
    let mut query = world.query_filtered::<(Entity, &Minion), (Without<Boss>, Without<Dead>)>();
    query
        .iter(world)
        .filter(|(_, minion)| Storey::at(minion.home) == Some(storey))
        .map(|(entity, _)| entity)
        .collect()
}

/// Takes away the enemies of a floor, except for some of them.
fn clear(game: &mut Game, storey: Storey, but: usize) {
    for enemy in enemies(game, storey).into_iter().skip(but) {
        game.app.world_mut().despawn(enemy);
    }
    game.steps(3);
}

/// Kills an enemy in a fight. `Game::hit` falls between two steps: an enemy that
/// sees nobody would heal before its death is noticed.
fn strike_down(game: &mut Game, player: Entity, enemy: Entity) {
    // Who has just arrived cannot be seen.
    game.app.world_mut().entity_mut(player).remove::<Shielded>();
    game.hit(player, SpellId::Slash, &[enemy], 1.0);
    game.steps(3);
    game.hit(player, SpellId::Slash, &[enemy], 1e6);
    game.steps(3);
    assert!(game.has::<Dead>(enemy));
}

#[test]
fn nothing_opens_until_everybody_on_the_floor_is_dead() {
    let (mut game, player, slot) = inside(DungeonId::DeadDragon);
    let first = slot.first();
    let ways = [Way::On, Way::Hole].map(|kind| way(&mut game, first, kind));
    clear(&mut game, first, 1);
    assert_eq!(copy(&mut game, slot).left_on(0), 1);
    for way in ways {
        assert!(!is_open(&game, way));
        use_it(&mut game, player, way, STAIRS);
        assert_eq!(floor(&game, player), Some(first));
    }

    // The last one falls in a fight, and not only from the count.
    let last = enemies(&mut game, first)[0];
    let beside = game.get::<Position>(last).0 + Vec2::X;
    game.place(player, beside);
    strike_down(&mut game, player, last);
    assert!(ways.iter().all(|way| is_open(&game, *way)));
    assert!(copy(&mut game, slot).is_clear(0));

    // Who comes later does not close them again.
    let late = first.layout().arrival;
    let late = (
        Actor::new(ActorKind::Goblin, late),
        Minion::new(None, late),
        Belongs(slot),
    );
    game.app.world_mut().spawn(late);
    game.steps(3);
    assert!(ways.iter().all(|way| is_open(&game, *way)));
}

#[test]
fn stairs_and_holes_lead_to_the_next_floor_and_back() {
    let (mut game, player, slot) = inside(DungeonId::DeadDragon);
    let first = slot.first();
    let second = first.next().unwrap();
    clear(&mut game, first, 0);
    clear(&mut game, second, 0);
    let way_back = game.get::<Inside>(player).way_back;

    let on = way(&mut game, first, Way::On);
    use_it(&mut game, player, on, STAIRS);
    assert_eq!(floor(&game, player), Some(second));
    let place = game.get::<Position>(player).0;
    assert!(place.distance(second.layout().arrival) < 0.1);
    assert!(game.has::<Shielded>(player), "one has time to look around");
    game.seconds(LOADING);

    let back = way(&mut game, second, Way::Back);
    use_it(&mut game, player, back, STAIRS);
    let place = game.get::<Position>(player).0;
    assert!(place.distance(first.layout().on.unwrap()) < 2.0);
    game.seconds(LOADING);

    let hole = way(&mut game, first, Way::Hole);
    use_it(&mut game, player, hole, STAIRS);
    let place = game.get::<Position>(player).0;
    assert!(place.distance(second.layout().landing.unwrap()) < 0.1);
    // The open world is still where it was.
    assert_eq!(game.get::<Inside>(player).way_back, way_back);
}

#[test]
fn a_secret_passage_stays_on_its_floor() {
    let (mut game, player, slot) = inside(DungeonId::DeadDragon);
    let first = slot.first();
    clear(&mut game, first, 0);
    let [one, other] = first.layout().secrets[0];
    let passage = way(&mut game, first, Way::Secret);
    assert!(is_open(&game, passage));
    let from = game.get::<Position>(passage).0;
    let to = if from == one { other } else { one };
    use_it(&mut game, player, passage, STAIRS);
    assert!(game.get::<Position>(player).0.distance(to) < 2.0);
    assert_eq!(copy(&mut game, slot).reached, 0);
}

#[test]
fn the_boss_waits_for_the_last_floor_to_be_free() {
    let (mut game, player, slot) = inside(DungeonId::DeadDragon);
    let last = slot.last();
    let world = game.app.world_mut();
    let mut bosses = world.query::<(Entity, &Boss)>();
    let boss = bosses.iter(world).find(|(_, boss)| boss.slot == slot);
    let boss = boss.unwrap().0;
    for storey in slot.storeys().filter(|storey| !storey.is_last()) {
        clear(&mut game, storey, 0);
    }
    clear(&mut game, last, 1);
    let guard = enemies(&mut game, last)[0];
    game.place(player, slot.lair().boss + Vec2::X * 3.0);
    game.steps(5);
    assert!(game.has::<Shielded>(boss));
    game.app.world_mut().despawn(guard);
    game.steps(5);
    assert!(!game.has::<Shielded>(boss));
}

#[test]
fn a_boss_leaves_its_gold_in_a_pile() {
    let (mut game, player, slot) = inside(DungeonId::DeadDragon);
    let last = slot.last();
    let world = game.app.world_mut();
    let mut bosses = world.query::<(Entity, &Boss, &ActorKind)>();
    let boss = bosses.iter(world).find(|(_, boss, _)| boss.slot == slot);
    let (boss, kind) = boss.map(|(boss, _, kind)| (boss, *kind)).unwrap();
    for storey in slot.storeys() {
        let guards = usize::from(storey.is_last());
        clear(&mut game, storey, guards);
    }
    let guard = enemies(&mut game, last)[0];
    game.place(player, slot.lair().boss + Vec2::X * 3.0);
    game.app.world_mut().despawn(guard);
    game.steps(5);
    game.set_health(boss, 0.0);
    game.seconds(1.0);
    let world = game.app.world_mut();
    let piles: Vec<u64> = world
        .query::<&GoldPile>()
        .iter(world)
        .map(|pile| pile.amount)
        .collect();
    assert_eq!(piles.len(), 1, "{piles:?}");
    let range = kind.def().gold;
    assert!(
        (range.least.into()..=range.most.into()).contains(&piles[0]),
        "{piles:?}"
    );
}

#[test]
fn the_shortcut_leads_only_where_somebody_has_been() {
    let (mut game, player, slot) = inside(DungeonId::Lighthouse);
    let (first, second) = (slot.first(), slot.storey(1).unwrap());
    let shortcut = way(&mut game, first, Way::Shortcut);
    assert!(!is_open(&game, shortcut));
    use_it(&mut game, player, shortcut, STAIRS);
    assert_eq!(floor(&game, player), Some(first));

    for storey in slot.storeys() {
        clear(&mut game, storey, 0);
    }
    assert!(!is_open(&game, shortcut), "free, but nobody has been there");
    let on = way(&mut game, first, Way::On);
    use_it(&mut game, player, on, STAIRS + LOADING);
    assert!(is_open(&game, shortcut));
    let up = way(&mut game, second, Way::Shortcut);
    use_it(&mut game, player, up, STAIRS + LOADING);
    assert_eq!(floor(&game, player), Some(first));
    use_it(&mut game, player, shortcut, STAIRS + LOADING);
    assert_eq!(floor(&game, player), Some(second));
}

#[test]
fn nobody_leaves_a_fight_through_the_stairs() {
    let (mut game, player, slot) = inside(DungeonId::DeadDragon);
    let first = slot.first();
    clear(&mut game, first, 0);
    let on = way(&mut game, first, Way::On);
    game.set(player, InCombat::default());
    use_it(&mut game, player, on, STAIRS);
    assert_eq!(floor(&game, player), Some(first));
    game.app.world_mut().entity_mut(player).remove::<InCombat>();

    // A stun in the middle of the wait.
    use_it(&mut game, player, on, 0.5);
    assert!(game.has::<Using>(player));
    game.apply(player, StatusId::Stunned.def());
    game.steps(2);
    assert!(!game.has::<Using>(player));
    game.seconds(STAIRS);
    assert_eq!(floor(&game, player), Some(first));

    // And death, which leaves the body where it is.
    game.seconds(3.0);
    use_it(&mut game, player, on, 0.5);
    game.set_health(player, 0.0);
    game.set(player, Dead);
    game.seconds(STAIRS);
    assert_eq!(floor(&game, player), Some(first));
}

#[test]
fn who_dies_comes_back_through_the_shortcut() {
    let (mut game, player, slot) = inside(DungeonId::DeadDragon);
    let friend = game.guest(5, START);
    go_in(&mut game, friend, slot);
    for storey in slot.storeys() {
        clear(&mut game, storey, 0);
    }
    for storey in slot.storeys().filter(|storey| !storey.is_last()) {
        let on = way(&mut game, storey, Way::On);
        use_it(&mut game, player, on, STAIRS + LOADING);
    }
    assert_eq!(floor(&game, player), Some(slot.last()));
    game.set_health(player, 0.0);
    game.set(player, Dead);
    game.respawn(player);
    assert!(!game.has::<Dead>(player) && !game.has::<Inside>(player));
    assert_eq!(floor(&game, player), None);

    go_in(&mut game, player, slot);
    let shortcut = way(&mut game, slot.first(), Way::Shortcut);
    use_it(&mut game, player, shortcut, STAIRS);
    assert_eq!(floor(&game, player), Some(slot.last()));
}

#[test]
fn from_the_last_floor_one_goes_out_beside_the_portal() {
    let (mut game, player, slot) = inside(DungeonId::Masquerade);
    let way_back = game.get::<Inside>(player).way_back;
    for storey in slot.storeys() {
        clear(&mut game, storey, 0);
    }
    let exit = |game: &mut Game| {
        let mut all = fixtures(game).into_iter();
        all.find(|(_, fixture, at)| {
            *fixture == Fixture::Exit(slot) && Storey::at(*at) == Some(slot.last())
        })
    };
    assert!(exit(&mut game).is_none(), "the boss is alive");

    game.place(player, slot.lair().boss + Vec2::X * 3.0);
    game.steps(5);
    let world = game.app.world_mut();
    let mut bosses = world.query::<(Entity, &Boss)>();
    let boss = bosses.iter(world).find(|(_, boss)| boss.slot == slot);
    let boss = boss.unwrap().0;
    strike_down(&mut game, player, boss);
    assert_eq!(copy(&mut game, slot).phase, Phase::Finished);
    // The other chests are not its own.
    let world = game.app.world_mut();
    let mut chests = world.query::<(&Fixture, &Belongs, &DungeonChest)>();
    let chest = chests
        .iter(world)
        .find(|(fixture, owner, _)| **fixture == Fixture::Chest && owner.0 == slot);
    assert!(chest.unwrap().2.0.is_unlocked);

    let (portal, ..) = exit(&mut game).expect("the way out");
    game.app.world_mut().entity_mut(player).remove::<InCombat>();
    use_it(&mut game, player, portal, PORTAL);
    assert_eq!(game.get::<Position>(player).0, way_back);
    assert!(!game.has::<Inside>(player));
}

#[test]
fn a_copy_that_closes_leaves_nothing_on_any_floor() {
    let (mut game, player, slot) = inside(DungeonId::Lighthouse);
    let way_back = game.get::<Inside>(player).way_back;
    game.place(player, slot.storey(3).unwrap().layout().arrival);
    let world = game.app.world_mut();
    let mut dungeons = world.query::<(Entity, &Dungeon)>();
    let dungeon = dungeons.iter(world).find(|(_, copy)| copy.slot == slot);
    let dungeon = dungeon.unwrap().0;
    game.set(dungeon, Closing(0.05));
    game.seconds(0.2);
    let world = game.app.world_mut();
    let mut belongings = world.query::<&Belongs>();
    assert_eq!(belongings.iter(world).filter(|it| it.0 == slot).count(), 0);
    assert!(world.get_entity(dungeon).is_err());
    assert_eq!(game.get::<Position>(player).0, way_back);
}

#[test]
fn a_small_chest_opens_once_and_only_when_its_guards_are_dead() {
    let (mut game, player, slot) = inside(DungeonId::Masquerade);
    // One that somebody guards.
    let (storey, at) = slot
        .storeys()
        .flat_map(|storey| {
            let chests = storey.layout().small_chests;
            chests.into_iter().map(move |at| (storey, at))
        })
        .find(|(storey, at)| {
            let mobs = storey.layout().mobs;
            mobs.iter()
                .any(|(_, home)| home.distance(*at) <= CHEST_GUARD)
        })
        .expect("a small chest with its guards");
    let mut all = fixtures(&mut game).into_iter();
    let (chest, fixture, _) = all.find(|(.., place)| *place == at).unwrap();
    assert_eq!(fixture, Fixture::SmallChest);
    game.seconds(0.5);
    assert!(!game.get::<DungeonChest>(chest).0.is_unlocked);
    use_it(&mut game, player, chest, 0.2);
    assert!(!game.has::<AtChest>(player));

    // Only those around it: the others can wait.
    for enemy in enemies(&mut game, storey) {
        let home = game.app.world().get::<Minion>(enemy).unwrap().home;
        if home.distance(at) <= CHEST_GUARD {
            game.app.world_mut().despawn(enemy);
        }
    }
    game.seconds(0.5);
    let found = game.get::<DungeonChest>(chest).0;
    assert!(found.is_unlocked);
    assert_eq!(found.items[0].unwrap().count, SMALL_PIECES);
    use_it(&mut game, player, chest, 0.2);
    assert!(game.has::<AtChest>(player));

    let mut content = game.app.world_mut().get_mut::<DungeonChest>(chest).unwrap();
    content.0.items = Default::default();
    game.seconds(1.0);
    let left = game.get::<DungeonChest>(chest).0;
    assert!(left.items.iter().all(Option::is_none));
}

#[test]
fn the_last_enemies_of_a_floor_are_told() {
    let (mut game, _, slot) = inside(DungeonId::DeadDragon);
    let told = |game: &mut Game| {
        let world = game.app.world_mut();
        let mut query = world.query::<(&Dungeon, &Stragglers)>();
        let mut copies = query.iter(world);
        let (_, last) = copies.find(|(copy, _)| copy.slot == slot).unwrap();
        last.0.len()
    };
    let many = usize::from(STRAGGLERS);
    clear(&mut game, slot.first(), many + 1);
    game.seconds(1.2);
    assert_eq!(told(&mut game), 0);
    clear(&mut game, slot.first(), many);
    game.seconds(1.2);
    assert_eq!(told(&mut game), many);
}

#[test]
fn enemies_of_a_floor_without_people_do_not_think() {
    let (mut game, player, slot) = inside(DungeonId::DeadDragon);
    let second = slot.storey(1).unwrap();
    let enemy = enemies(&mut game, second)[0];
    let home = game.get::<Position>(enemy).0;
    // One that was left hurt far from its place still goes back.
    game.place(enemy, second.beside(second.beside(home)));
    game.set_health(enemy, 10.0);
    game.seconds(3.0);
    assert!(game.get::<Position>(enemy).0.distance(home) < 0.6);
    assert!(game.health(enemy) > 10.0);
    // And everybody wakes up when somebody comes.
    game.place(player, home + Vec2::X * 2.0);
    game.app.world_mut().entity_mut(player).remove::<Shielded>();
    game.seconds(3.0);
    assert!(game.has::<InCombat>(player));
}

static MAP: LazyLock<Map> = LazyLock::new(|| Map::open(START, ARENA));

/// One copy of each dungeon, floor by floor.
fn all_floors() -> impl Iterator<Item = Storey> {
    let slots = DungeonId::ALL.into_iter().map(slot_of);
    slots.flat_map(Slot::storeys)
}

/// Steps on foot from some tiles to all those that can be reached, without the
/// ones that `allowed` refuses.
fn steps_from(starts: &[Vec2], allowed: impl Fn(IVec2) -> bool) -> HashMap<IVec2, usize> {
    let mut steps: HashMap<_, _> = starts.iter().map(|at| (tile_of(*at), 0)).collect();
    let mut queue: VecDeque<IVec2> = starts.iter().map(|at| tile_of(*at)).collect();
    while let Some(at) = queue.pop_front() {
        for side in [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y] {
            let next = at + side;
            let is_free = MAP.is_walkable(next) && allowed(next);
            if is_free && !steps.contains_key(&next) {
                steps.insert(next, steps[&at] + 1);
                queue.push_back(next);
            }
        }
    }
    steps
}

/// Where one stands to go on: in front of the stairs, or of the boss.
fn goal(storey: Storey) -> Vec2 {
    let layout = storey.layout();
    let on = layout.on.map(|on| storey.beside(on));
    on.or(layout.lair.map(|lair| lair.boss)).unwrap()
}

/// The shortest way through a floor, one tile after the other.
fn shortest(storey: Storey) -> Vec<IVec2> {
    let steps = steps_from(&[storey.layout().arrival], |_| true);
    let mut at = tile_of(goal(storey));
    let mut path = vec![at];
    while steps[&at] > 0 {
        let sides = [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y];
        let mut around = sides.into_iter().map(|side| at + side);
        at = around
            .find(|next| steps.get(next).is_some_and(|step| *step + 1 == steps[&at]))
            .unwrap();
        path.push(at);
    }
    path
}

fn gap(a: IVec2, b: IVec2) -> f32 {
    a.as_vec2().distance(b.as_vec2())
}

#[test]
fn every_floor_is_long_and_full_of_enemies() {
    for storey in all_floors() {
        let name = (storey.slot.dungeon(), storey.level);
        let steps = shortest(storey).len() - 1;
        assert!(steps >= 180, "{name:?}: {steps} steps");
        let mobs = storey.layout().mobs.len();
        assert!((14..=28).contains(&mobs), "{name:?}: {mobs} enemies");
    }
}

#[test]
fn everything_on_a_floor_can_be_reached() {
    for storey in all_floors() {
        let name = (storey.slot.dungeon(), storey.level);
        let layout = storey.layout();
        let on_foot = steps_from(&[layout.arrival], |_| true);
        let mut needed: Vec<Vec2> = layout.mobs.iter().map(|(_, home)| *home).collect();
        let beside = [
            layout.on,
            layout.hole,
            Some(layout.back),
            Some(layout.shortcut),
        ];
        needed.extend(beside.into_iter().flatten().map(|at| storey.beside(at)));
        needed.extend(layout.landing);
        needed.push(goal(storey));
        if let Some(lair) = layout.lair {
            needed.extend([storey.beside(lair.chest), lair.exit]);
        }
        for at in needed {
            assert!(on_foot.contains_key(&tile_of(at)), "{name:?}: {at}");
        }

        // A closed room is only behind a secret passage.
        let mut starts = vec![layout.arrival];
        for pair in &layout.secrets {
            let ends = pair.map(|end| storey.beside(end));
            assert!(
                ends.iter().any(|end| on_foot.contains_key(&tile_of(*end))),
                "{name:?}: nobody finds the secret"
            );
            starts.extend(ends);
        }
        let all = steps_from(&starts, |_| true);
        for at in &layout.small_chests {
            assert!(all.contains_key(&tile_of(storey.beside(*at))), "{name:?}");
        }
        let corner = storey.corner();
        let side = drago_rules::dungeons::MAP_SIDE as i32;
        for at in (0..side * side).map(|index| corner + IVec2::new(index % side, index / side)) {
            let is_lost = MAP.is_walkable(at) && !all.contains_key(&at);
            assert!(!is_lost, "{name:?}: nobody can get to {}", at - corner);
        }
    }
}

#[test]
fn every_floor_has_side_ways_a_ring_and_a_chest_off_the_way() {
    /// Farther than this from the shortest way one is somewhere else.
    const ASIDE: f32 = 8.0;
    for storey in all_floors() {
        let name = (storey.slot.dungeon(), storey.level);
        let layout = storey.layout();
        let path = shortest(storey);
        let is_aside = |at: IVec2| path.iter().all(|step| gap(*step, at) > ASIDE);

        let mut aside: HashSet<IVec2> = steps_from(&[layout.arrival], |_| true)
            .into_keys()
            .filter(|at| is_aside(*at))
            .collect();
        let mut branches = 0;
        while let Some(&start) = aside.iter().next() {
            let start = start.as_vec2() + 0.5;
            let branch = steps_from(&[start], |at| aside.contains(&at));
            aside.retain(|at| !branch.contains_key(at));
            branches += usize::from(branch.len() >= 30);
        }
        assert!(branches >= 2, "{name:?}: {branches} side ways");

        let mut chests = layout.small_chests.iter();
        assert!(
            chests.any(|at| is_aside(tile_of(*at))),
            "{name:?}: no chest"
        );

        // With a large piece of the shortest way closed there is another one.
        let end = tile_of(goal(storey));
        let has_ring = path[15..path.len() - 15].iter().any(|closed| {
            let others = steps_from(&[layout.arrival], |at| gap(at, *closed) > 6.0);
            others.contains_key(&end)
        });
        assert!(has_ring, "{name:?}: no ring");
    }
}

#[test]
fn every_dungeon_has_a_hole_and_a_secret() {
    for dungeon in DungeonId::ALL {
        let layouts: Vec<_> = slot_of(dungeon).storeys().map(Storey::layout).collect();
        assert!(layouts.iter().any(|layout| layout.hole.is_some()));
        assert!(layouts.iter().any(|layout| !layout.secrets.is_empty()));
    }
}
