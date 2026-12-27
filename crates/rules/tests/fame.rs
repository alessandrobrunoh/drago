//! Who earns fame from a fallen enemy, how much, and what makes it grow faster.

mod common;

use bevy::prelude::*;
use common::{ARENA, Game, START};
use drago_rules::{
    actors::{
        ActorKind,
        enemies::{Called, Minion},
        player::PlayerCommand,
    },
    combat::{
        damage::Dead,
        definition::EffectKind,
        spells::{SpellId, StatusId},
        status::Statuses,
    },
    config::FAME_RANGE,
    fame::Fame,
    items::{
        catalog::ItemId,
        inventory::{Inventory, Item, Place},
    },
    social::Party,
    world::grid::{Camp, Map},
};

const HOME: Vec2 = Vec2::new(START.x + 10.0, START.y);

/// One enemy in its camp, with the single player too far to have a part.
fn camp(kind: ActorKind) -> (Game, Entity) {
    let mut map = Map::open(START, ARENA);
    map.camps.push(Camp {
        position: HOME,
        members: vec![kind],
    });
    let mut game = Game::on(map);
    let world = game.app.world_mut();
    let enemy = world
        .query_filtered::<Entity, With<Minion>>()
        .single(world)
        .unwrap();
    let player = game.player();
    game.place(player, HOME - Vec2::X * (FAME_RANGE + 20.0));
    (game, enemy)
}

/// People around the camp, all in this party or alone.
fn people<const N: usize>(game: &mut Game, party: Option<Party>) -> [Entity; N] {
    std::array::from_fn(|index| {
        let who = game.guest(index as u64 + 1, HOME + Vec2::new(3.0, index as f32));
        if let Some(party) = party {
            game.set(who, party);
        }
        who
    })
}

/// A single blow is enough.
fn slay(game: &mut Game, who: Entity, enemy: Entity) {
    game.hit(who, SpellId::Slash, &[enemy], 1e7);
    game.steps(2);
}

fn fame(game: &Game, who: Entity) -> u64 {
    game.get::<Fame>(who).0
}

#[test]
fn everybody_starts_from_nothing_and_a_goblin_is_worth_a_hundred() {
    let (mut game, goblin) = camp(ActorKind::Goblin);
    let [anna] = people(&mut game, None);
    let host = game.player();
    assert_eq!((fame(&game, anna), fame(&game, host)), (0, 0));
    slay(&mut game, anna, goblin);
    assert_eq!(fame(&game, anna), 100);
    game.seconds(3.0);
    assert_eq!(fame(&game, anna), 100, "only once");
    assert_eq!(fame(&game, host), 0);
}

#[test]
fn a_party_shares_even_with_who_did_not_hit() {
    let (mut game, goblin) = camp(ActorKind::Goblin);
    let [anna, bruno] = people(&mut game, Some(Party(1)));
    slay(&mut game, anna, goblin);
    assert_eq!((fame(&game, anna), fame(&game, bruno)), (50, 50));
}

#[test]
fn who_is_dead_or_far_has_no_part_and_takes_nothing_away() {
    let (mut game, goblin) = camp(ActorKind::Goblin);
    let [anna, dead, far, near] = people(&mut game, Some(Party(1)));
    game.set_health(dead, 0.0);
    game.place(far, HOME + Vec2::X * (FAME_RANGE + 1.0));
    game.place(near, HOME + Vec2::X * (FAME_RANGE - 1.0));
    game.steps(2);
    assert!(game.has::<Dead>(dead));
    slay(&mut game, anna, goblin);
    assert_eq!((fame(&game, anna), fame(&game, near)), (50, 50));
    assert_eq!((fame(&game, dead), fame(&game, far)), (0, 0));
}

#[test]
fn strangers_share_only_if_they_fight() {
    let (mut game, goblin) = camp(ActorKind::Goblin);
    let [anna, bruno, healer, idle] = people(&mut game, None);
    // Only a companion can be healed.
    for who in [bruno, healer] {
        game.set(who, Party(1));
    }
    game.hit(bruno, SpellId::Slash, &[goblin], 5.0);
    game.steps(1);
    game.set_health(bruno, 100.0);
    game.affect(healer, bruno, EffectKind::Heal(40.0));
    game.steps(1);
    slay(&mut game, anna, goblin);
    for who in [anna, bruno, healer] {
        assert_eq!(fame(&game, who), 33);
    }
    assert_eq!(fame(&game, idle), 0);
}

#[test]
fn the_elixir_helps_only_who_drank_it() {
    let (mut game, goblin) = camp(ActorKind::Goblin);
    let [anna, bruno] = people(&mut game, Some(Party(1)));
    game.apply(bruno, StatusId::Renowned.def());
    slay(&mut game, anna, goblin);
    assert_eq!((fame(&game, anna), fame(&game, bruno)), (50, 75));
}

#[test]
fn who_was_called_is_worth_nothing() {
    let (mut game, goblin) = camp(ActorKind::Goblin);
    let [anna] = people(&mut game, None);
    game.set(goblin, Called);
    slay(&mut game, anna, goblin);
    assert_eq!(fame(&game, anna), 0);
}

#[test]
fn the_dragon_gives_its_fame_once() {
    let mut game = Game::new();
    let (player, dragon) = (game.player(), game.dragon());
    game.place(player, ARENA.center + Vec2::X * 4.0);
    game.set_health(player, 1e9);
    game.steps(3);
    slay(&mut game, player, dragon);
    assert_eq!(fame(&game, player), 20_000);
    // The animation, the chest and the wait.
    game.seconds(10.0);
    assert_eq!(fame(&game, player), 20_000);
}

/// The single player, with some elixirs in a place of the bag.
fn with_elixirs(count: u8) -> (Game, Entity, Place) {
    let mut game = Game::new();
    let player = game.player();
    let elixirs = Item::stack(ItemId::FameElixir, count);
    let place = game.inventory(player).place_for(elixirs).unwrap();
    assert!(game.inventory(player).add(elixirs));
    (game, player, place)
}

fn drink(game: &mut Game, place: Place, item: ItemId) {
    game.command(PlayerCommand::Consume { place, item });
    // Replicon delivers the local command after this frame's fixed update.
    game.steps(2);
}

fn left(game: &Game, player: Entity) -> Option<f32> {
    let statuses = game.get::<Statuses>(player);
    let mut lasting = statuses.lasting();
    let left = lasting.next().map(|(_, seconds)| seconds);
    assert_eq!(lasting.next(), None, "it does not add up");
    left
}

#[test]
fn an_elixir_is_used_one_at_a_time_and_lasts_an_hour() {
    let (mut game, player, place) = with_elixirs(3);
    assert_eq!(left(&game, player), None);
    drink(&mut game, place, ItemId::FameElixir);
    assert_eq!(game.inventory(player).count(ItemId::FameElixir), 2);
    assert!((3599.0..=3600.0).contains(&left(&game, player).unwrap()));

    game.seconds(20.0);
    assert!((3578.0..=3581.0).contains(&left(&game, player).unwrap()));
    drink(&mut game, place, ItemId::FameElixir);
    assert_eq!(game.inventory(player).count(ItemId::FameElixir), 1);
    assert!((3599.0..=3600.0).contains(&left(&game, player).unwrap()));
    let statuses = game.get::<Statuses>(player);
    assert_eq!(statuses.level_of(StatusId::Renowned.def()), 1);
    assert_eq!(statuses.fame_multiplier(), 1.5);

    drink(&mut game, place, ItemId::FameElixir);
    let inventory = game.get::<Inventory>(player);
    assert!(inventory.items().all(|(other, _)| other != place), "empty");
}

#[test]
fn only_an_elixir_in_the_bag_of_the_living_is_used() {
    let (mut game, player, place) = with_elixirs(2);
    let vault = Place::Vault(0);
    assert!(
        game.inventory(player)
            .put(vault, Item::new(ItemId::FameElixir))
    );
    let before = game.get::<Inventory>(player);
    let (other, item) = before
        .items()
        .find(|(other, _)| matches!(other, Place::Bag(_)) && *other != place)
        .expect("something else is in the bag");
    for (place, id) in [
        (vault, ItemId::FameElixir),
        (other, ItemId::FameElixir),
        (place, item.id),
        (other, item.id),
        (Place::Bag(usize::MAX), ItemId::FameElixir),
    ] {
        drink(&mut game, place, id);
        assert_eq!(left(&game, player), None, "{place:?} {id:?}");
        assert_eq!(game.get::<Inventory>(player), before);
    }

    game.set_health(player, 0.0);
    game.steps(2);
    assert!(game.has::<Dead>(player));
    // Who dies loses the bag.
    *game.inventory(player) = before.clone();
    drink(&mut game, place, ItemId::FameElixir);
    assert_eq!(left(&game, player), None);
    assert_eq!(game.get::<Inventory>(player), before);
}
