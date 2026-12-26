//! What the fallen leave: who takes it, until when, and what never happens to it.

mod common;

use bevy::prelude::*;
use common::{ARENA, Game, START};
use drago_rules::{
    actors::{
        ActorKind, Position,
        enemies::{Called, Minion},
        player::{Order, PlayerCommand},
    },
    combat::{damage::Dead, fight::InCombat},
    config::{PLAYER_RESPAWN, SACK_TIME, START_GOLD, WALK_AWAY},
    gold::{Gold, GoldReason, Ledger},
    items::{
        catalog::{ItemId, Slot},
        drops::loot,
        inventory::{Item, Place, Signature},
        sack::{AtSack, Fallen, Sack, SackContent, Taking},
    },
    world::{
        grid::{Camp, Map},
        random::Rng,
    },
};

const HELMET: ItemId = ItemId::PlateHelmet;

fn fallen(position: Vec2, gold: u64, items: &[Item]) -> Fallen {
    Fallen {
        name: "Luca".to_owned(),
        position,
        gold,
        items: items.to_vec(),
    }
}

/// Puts a sack on the ground, as if somebody just fell.
fn leave(game: &mut Game, position: Vec2, gold: u64, items: &[Item]) -> Entity {
    let bundle = fallen(position, gold, items).into_bundle(SACK_TIME);
    let sack = game.app.world_mut().spawn(bundle).id();
    game.steps(1);
    sack
}

fn sacks(game: &mut Game) -> Vec<(Entity, Vec2)> {
    let world = game.app.world_mut();
    let mut found = world.query_filtered::<(Entity, &Position), With<Sack>>();
    found
        .iter(world)
        .map(|(entity, position)| (entity, position.0))
        .collect()
}

fn exists(game: &Game, entity: Entity) -> bool {
    game.app.world().get_entity(entity).is_ok()
}

fn gold(game: &Game, player: Entity) -> u64 {
    game.get::<Gold>(player).0
}

fn owned(game: &mut Game, player: Entity, item: ItemId) -> u32 {
    game.inventory(player).count(item)
}

/// The numbers of what the player sees in the open sack.
fn seen(game: &Game, player: Entity) -> Vec<(u32, ItemId)> {
    let open = game.get::<AtSack>(player);
    open.items
        .iter()
        .map(|kept| (kept.number, kept.item.id))
        .collect()
}

fn open(game: &mut Game, player: Entity, sack: Entity) {
    game.command_from(player, PlayerCommand::OpenSack(sack));
    game.steps(3);
    assert!(game.has::<AtSack>(player));
}

#[test]
fn a_sack_is_reached_opened_and_emptied() {
    let mut game = Game::new();
    let player = game.player();
    let wood = Item::stack(ItemId::LightWood, 12);
    let sack = leave(
        &mut game,
        START + Vec2::X * 6.0,
        70,
        &[Item::new(HELMET), wood],
    );
    game.command(PlayerCommand::OpenSack(sack));
    game.steps(3);
    assert!(!game.has::<AtSack>(player), "it is still far");
    game.seconds(2.0);
    let window = game.get::<AtSack>(player);
    assert_eq!((window.name.as_str(), window.gold), ("Luca", 70));
    assert_eq!(
        seen(&game, player),
        [(0, HELMET), (1, ItemId::LightWood)],
        "each one with its number"
    );
    assert!(window.left < SACK_TIME && window.left > SACK_TIME - 5.0);
    assert_eq!(game.get::<Order>(player), Order::None);

    game.command(PlayerCommand::Take(Taking::Item(1)));
    game.steps(2);
    assert_eq!(owned(&mut game, player, ItemId::LightWood), 12);
    assert_eq!(seen(&game, player), [(0, HELMET)]);

    game.command(PlayerCommand::Take(Taking::All));
    game.steps(2);
    assert_eq!(owned(&mut game, player, HELMET), 1);
    assert_eq!(gold(&game, player), START_GOLD + 70);
    // An empty sack goes away, and its window with it.
    assert!(!exists(&game, sack));
    assert!(!game.has::<AtSack>(player));
}

#[test]
fn an_item_goes_to_one_player_only() {
    let mut game = Game::new();
    let host = game.player();
    let guest = game.guest(7, START + Vec2::X);
    let sack = leave(
        &mut game,
        START + Vec2::Y,
        0,
        &[Item::new(HELMET), Item::new(ItemId::PlateBoots)],
    );
    for player in [host, guest] {
        game.command_from(player, PlayerCommand::OpenSack(sack));
    }
    game.steps(4);
    // Both ask in the same step, the second one from an old picture.
    game.command_from(guest, PlayerCommand::Take(Taking::Item(0)));
    game.command_from(host, PlayerCommand::Take(Taking::Item(0)));
    game.steps(2);
    let owners = [host, guest].map(|player| owned(&mut game, player, HELMET));
    assert_eq!(owners, [0, 1], "who comes first, takes");
    // Nobody took the other one by mistake, and both see what is left.
    for player in [host, guest] {
        assert_eq!(owned(&mut game, player, ItemId::PlateBoots), 0);
        assert_eq!(seen(&game, player), [(1, ItemId::PlateBoots)]);
    }
}

#[test]
fn gold_is_given_once() {
    let mut game = Game::new();
    let host = game.player();
    let guest = game.guest(7, START + Vec2::X);
    let sack = leave(&mut game, START + Vec2::Y, 55, &[Item::new(HELMET)]);
    for player in [host, guest] {
        open(&mut game, player, sack);
    }
    for player in [host, guest, host] {
        game.command_from(player, PlayerCommand::Take(Taking::Gold));
    }
    game.steps(2);
    assert_eq!(gold(&game, host), START_GOLD + 55);
    assert_eq!(gold(&game, guest), START_GOLD);
}

#[test]
fn what_does_not_fit_in_the_bag_stays_in_the_sack() {
    let mut game = Game::new();
    let player = game.player();
    let mut inventory = game.inventory(player);
    while inventory.add(Item::new(ItemId::PlateBoots)) {}
    let sack = leave(&mut game, START + Vec2::Y, 30, &[Item::new(HELMET)]);
    open(&mut game, player, sack);
    game.command(PlayerCommand::Take(Taking::All));
    game.steps(2);
    assert_eq!(owned(&mut game, player, HELMET), 0);
    assert_eq!(gold(&game, player), START_GOLD + 30, "Gold always fits");
    assert_eq!(seen(&game, player), [(0, HELMET)]);
    assert!(exists(&game, sack));
}

#[test]
fn a_sack_disappears_after_three_minutes_wherever_it_is() {
    let mut game = Game::new();
    let near = leave(&mut game, START + Vec2::Y, 20, &[Item::new(HELMET)]);
    // Nobody is around this one.
    let far = leave(&mut game, START + Vec2::splat(150.0), 5, &[]);
    let player = game.player();
    open(&mut game, player, near);
    game.seconds(f64::from(SACK_TIME) - 2.0);
    assert!(exists(&game, near) && exists(&game, far));
    game.seconds(3.0);
    assert!(!exists(&game, near) && !exists(&game, far));
    assert!(!game.has::<AtSack>(player));
    assert_eq!(game.resource::<Ledger>().total(GoldReason::Expired), 25);
}

#[test]
fn a_sack_closes_far_away_and_at_death_but_not_for_a_blow() {
    let mut game = Game::new();
    let player = game.player();
    let sack = leave(&mut game, START + Vec2::Y, 1, &[Item::new(HELMET)]);
    open(&mut game, player, sack);
    game.set(player, InCombat::default());
    game.steps(3);
    assert!(game.has::<AtSack>(player), "a blow does not close it");

    let away = START + Vec2::Y * (WALK_AWAY + 1.5);
    game.place(player, away);
    // Asked before the window closes: too far anyway.
    game.command(PlayerCommand::Take(Taking::All));
    game.steps(2);
    assert!(!game.has::<AtSack>(player));
    assert_eq!(gold(&game, player), START_GOLD);

    game.place(player, START);
    open(&mut game, player, sack);
    game.set_health(player, 0.0);
    game.steps(3);
    assert!(game.has::<Dead>(player) && !game.has::<AtSack>(player));
}

#[test]
fn a_closed_sack_gives_nothing() {
    let mut game = Game::new();
    let player = game.player();
    let sack = leave(&mut game, START + Vec2::Y, 9, &[Item::new(HELMET)]);
    game.command(PlayerCommand::Take(Taking::All));
    game.steps(2);
    open(&mut game, player, sack);
    game.command(PlayerCommand::CloseSack);
    game.steps(1);
    game.command(PlayerCommand::Take(Taking::All));
    game.steps(2);
    assert_eq!(gold(&game, player), START_GOLD);
    assert_eq!(owned(&mut game, player, HELMET), 0);
    // A number that was never there changes nothing either.
    open(&mut game, player, sack);
    game.command(PlayerCommand::Take(Taking::Item(u32::MAX)));
    game.steps(2);
    assert_eq!(seen(&game, player), [(0, HELMET)]);
}

#[test]
fn sacks_never_hide_each_other_and_an_empty_one_is_not_left() {
    let mut game = Game::new();
    let spot = START + Vec2::X * 5.0;
    for index in 0..12 {
        game.app
            .world_mut()
            .write_message(fallen(spot, index, &[]));
    }
    game.steps(3);
    let places = sacks(&mut game);
    assert_eq!(places.len(), 11, "the one without anything is not there");
    for (index, (_, one)) in places.iter().enumerate() {
        for (_, other) in &places[index + 1..] {
            assert!(one.distance(*other) > 0.7, "{one} {other}");
        }
    }
}

/// Somebody falls: what they carried is on the ground in the same step.
fn kill(game: &mut Game, player: Entity) {
    game.set_health(player, 0.0);
    game.steps(2);
    assert!(game.has::<Dead>(player));
}

/// Until who fell is back at the start.
fn wake_up(game: &mut Game, player: Entity) {
    game.seconds(f64::from(PLAYER_RESPAWN) + 0.2);
    assert!(!game.has::<Dead>(player));
}

fn everything(game: &mut Game, player: Entity) -> Vec<(Place, Item)> {
    game.inventory(player).items().collect()
}

#[test]
fn who_dies_leaves_everything_but_the_gold() {
    let mut game = Game::new();
    let spot = START + Vec2::X * 3.0;
    let luca = game.guest(7, spot);
    let winner = game.guest(8, spot + Vec2::X);
    let mut helmet = Item::new(HELMET);
    helmet.created_by = Signature::new("Anna");
    helmet.serial = Some(42);
    let spear = (Place::Vault(0), Item::new(ItemId::DragonSpear));
    let mut inventory = game.inventory(luca);
    // Five things worn, and twelve in the bag.
    assert!(inventory.add(helmet) && inventory.add(Item::stack(ItemId::LightWood, 12)));
    for _ in 0..8 {
        assert!(inventory.add(Item::new(ItemId::PlateBoots)));
    }
    assert!(inventory.put(spear.0, spear.1));
    let mut carried = everything(&mut game, luca);
    carried.retain(|thing| *thing != spear);
    assert_eq!(carried.len(), 17);

    kill(&mut game, luca);
    assert_eq!(everything(&mut game, luca), [spear], "the vault is safe");
    assert_eq!(gold(&game, luca), START_GOLD);
    let found = sacks(&mut game);
    let [(sack, place)] = found[..] else {
        panic!("one sack: {found:?}");
    };
    assert_eq!(place, spot);
    let left: Vec<Item> = game.get::<SackContent>(sack).items().collect();
    assert_eq!(left.len(), 17);
    for (_, item) in &carried {
        assert!(left.contains(item), "{item:?}");
    }

    // The very same items go to who comes first.
    open(&mut game, winner, sack);
    let window = game.get::<AtSack>(winner);
    assert_eq!((window.name.as_str(), window.gold), ("Ospite 7", 0));
    let (number, _) = *seen(&game, winner)
        .iter()
        .find(|(_, id)| *id == HELMET)
        .expect("the helmet is there");
    game.command_from(winner, PlayerCommand::Take(Taking::Item(number)));
    game.steps(2);
    let taken = everything(&mut game, winner);
    assert!(taken.iter().any(|(_, item)| *item == helmet));
    assert_eq!(seen(&game, winner).len(), 16);
}

#[test]
fn who_has_nothing_left_wakes_up_with_a_wooden_sword() {
    let mut game = Game::new();
    let player = game.player();
    let sword = (
        Place::Equipped(Slot::Weapon),
        Item::new(ItemId::WoodenSword),
    );
    kill(&mut game, player);
    assert!(everything(&mut game, player).is_empty());
    wake_up(&mut game, player);
    assert_eq!(everything(&mut game, player), [sword]);
    assert_eq!(gold(&game, player), START_GOLD);
    assert_eq!(sacks(&mut game).len(), 1);

    // It is not in the sack, and without anything else there is no sack.
    kill(&mut game, player);
    assert_eq!(sacks(&mut game).len(), 1);
    wake_up(&mut game, player);
    assert_eq!(everything(&mut game, player), [sword]);
}

#[test]
fn who_comes_back_in_time_finds_everything() {
    let mut game = Game::new();
    let player = game.player();
    let before = everything(&mut game, player);
    game.place(player, START + Vec2::X * 6.0);
    game.steps(2);
    kill(&mut game, player);
    let (sack, _) = sacks(&mut game)[0];
    wake_up(&mut game, player);
    assert_eq!(game.get::<Position>(player).0, START);

    game.command(PlayerCommand::OpenSack(sack));
    game.seconds(3.0);
    game.command(PlayerCommand::Take(Taking::All));
    game.steps(2);
    assert!(!exists(&game, sack));
    for (_, item) in before {
        let count = game.inventory(player).count(item.id);
        assert_eq!(count, 1, "{item:?}");
    }
    // The real sword takes the place of the wooden one.
    let sword = everything(&mut game, player)
        .into_iter()
        .find(|(_, item)| item.id == ItemId::Sword);
    let (from, _) = sword.expect("in the bag");
    let to = Place::Equipped(Slot::Weapon);
    game.command(PlayerCommand::MoveItem { from, to });
    game.steps(2);
    assert_eq!(game.weapon(player), Some(ItemId::Sword));
    let mut owned = everything(&mut game, player).into_iter();
    assert!(owned.all(|(_, item)| item.id != ItemId::WoodenSword));
}

#[test]
fn enemies_leave_what_their_card_says() {
    let mut rng = Rng::new(3);
    let rolls = 20_000;
    for kind in ActorKind::ALL {
        let def = kind.def();
        let mut most = 0;
        let mut found = vec![0; def.loot.len()];
        for _ in 0..rolls {
            let (gold, items) = loot(kind, &mut rng);
            assert!((def.gold.least.into()..=def.gold.most.into()).contains(&gold));
            most = most.max(gold);
            for item in items {
                let line = def
                    .loot
                    .iter()
                    .position(|line| line.items.contains(&item.id))
                    .expect("it is on the card");
                assert!((def.loot[line].least..=def.loot[line].most).contains(&item.count));
                found[line] += 1;
            }
        }
        // The most is included.
        assert_eq!(most, u64::from(def.gold.most), "{}", def.name);
        for (line, count) in def.loot.iter().zip(found) {
            let share = count as f32 * 100.0 / rolls as f32;
            assert!((share - line.chance).abs() < 1.5, "{}: {share}", def.name);
        }
    }
}

#[test]
fn an_enemy_leaves_its_gold_but_not_one_that_was_called() {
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
    let left = sacks(&mut game);
    assert_eq!(left.len(), 1);
    let content = game.get::<SackContent>(left[0].0);
    let range = ActorKind::Goblin.def().gold;
    assert!((range.least.into()..=range.most.into()).contains(&content.gold()));
    // What enemies leave is new, and is written down.
    let total = game.resource::<Ledger>().total(GoldReason::Enemies);
    assert_eq!(total, content.gold());
}
