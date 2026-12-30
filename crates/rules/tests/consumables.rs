//! Potions and foods: the two slots that hold them and what using them does.

mod common;

use bevy::prelude::*;
use common::{Game, START};
use drago_rules::{
    actors::player::PlayerCommand,
    combat::{
        cast::{Aim, Casting, Cooldowns},
        fight::InCombat,
        spells::{SpellId, StatusId},
        status::Statuses,
    },
    config::WORN_STACK,
    items::{
        catalog::{ItemId, Slot},
        inventory::{Inventory, Item, Place},
    },
};

const POTION: Place = Place::Equipped(Slot::Potion);
const FOOD: Place = Place::Equipped(Slot::Food);

/// The single player, who has lost half of their health.
fn hurt() -> (Game, Entity) {
    let mut game = Game::new();
    let player = game.player();
    let half = game.full_health(player) / 2.0;
    game.set_health(player, half);
    (game, player)
}

fn wear(game: &mut Game, player: Entity, place: Place, item: ItemId, count: u8) {
    assert!(game.inventory(player).put(place, Item::stack(item, count)));
}

/// Puts a pile in the bag and tells where it went.
fn carry(game: &mut Game, player: Entity, item: ItemId, count: u8) -> Place {
    let pile = Item::stack(item, count);
    let mut inventory = game.inventory(player);
    let place = inventory.place_for(pile).expect("room");
    assert!(inventory.add(pile));
    place
}

fn count_at(game: &Game, player: Entity, place: Place) -> u8 {
    game.get::<Inventory>(player)
        .items()
        .find(|(at, _)| *at == place)
        .map_or(0, |(_, item)| item.count)
}

fn drink(game: &mut Game, player: Entity, spell: SpellId) {
    game.cast(player, spell, START, None);
    game.steps(2);
}

fn eat(game: &mut Game, item: ItemId) {
    game.command(PlayerCommand::Consume { place: FOOD, item });
    // The values follow the status one step later.
    game.steps(3);
}

#[test]
fn a_slot_takes_ten_pieces_by_every_road() {
    let (mut game, player) = hurt();
    let bag = carry(&mut game, player, ItemId::HealingPotion, 25);

    assert!(game.inventory(player).swap(bag, POTION, None));
    assert_eq!(count_at(&game, player, POTION), WORN_STACK);
    assert_eq!(count_at(&game, player, bag), 15);
    // Full: nothing else goes in.
    game.inventory(player).swap(bag, POTION, None);
    assert_eq!(count_at(&game, player, POTION), 10);
    assert_eq!(count_at(&game, player, bag), 15);

    // What was taken out is made up again, up to ten.
    assert!(
        game.inventory(player)
            .take_from(POTION, ItemId::HealingPotion)
            .is_some()
    );
    wear(&mut game, player, POTION, ItemId::HealingPotion, 4);
    assert!(game.inventory(player).swap(bag, POTION, None));
    assert_eq!(count_at(&game, player, POTION), 10);
    assert_eq!(count_at(&game, player, bag), 9);

    assert!(
        !game
            .inventory(player)
            .put(FOOD, Item::stack(ItemId::MushroomSoup, 11))
    );
}

#[test]
fn a_different_consumable_swaps_only_if_both_fit() {
    let (mut game, player) = hurt();
    wear(&mut game, player, POTION, ItemId::HealingPotion, 10);
    let many = carry(&mut game, player, ItemId::StonePotion, 25);
    let before = game.get::<Inventory>(player);

    // Ten would be worn, and the other ten would have nowhere to go back to.
    assert!(!game.inventory(player).swap(many, POTION, None));
    // And the other way round, 25 would end up worn.
    assert!(!game.inventory(player).swap(POTION, many, None));
    assert_eq!(game.get::<Inventory>(player), before);

    let few = carry(&mut game, player, ItemId::FireVial, 8);
    assert!(game.inventory(player).swap(few, POTION, None));
    assert_eq!(count_at(&game, player, POTION), 8);
    assert_eq!(count_at(&game, player, few), 10);
}

#[test]
fn random_moves_never_lose_or_make_pieces() {
    let (mut game, player) = hurt();
    let kinds = [
        ItemId::HealingPotion,
        ItemId::StonePotion,
        ItemId::MushroomSoup,
        ItemId::HunterStew,
    ];
    for (index, kind) in kinds.into_iter().enumerate() {
        carry(&mut game, player, kind, 7 + 11 * index as u8);
    }
    let mut places = vec![POTION, FOOD, Place::Vault(0), Place::Vault(1)];
    places.extend(
        game.get::<Inventory>(player)
            .items()
            .filter_map(|(place, item)| item.def().is_consumable().then_some(place)),
    );
    let totals = |inventory: &Inventory| {
        kinds.map(|kind| {
            inventory
                .items()
                .filter(|(_, item)| item.id == kind)
                .map(|(_, item)| u32::from(item.count))
                .sum::<u32>()
        })
    };
    let wanted = totals(&game.get::<Inventory>(player));

    let mut seed: u64 = 7;
    let mut pick = || {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        places[(seed >> 33) as usize % places.len()]
    };
    for _ in 0..3000 {
        let (from, to) = (pick(), pick());
        game.inventory(player).swap(from, to, None);
        let inventory = game.get::<Inventory>(player);
        assert_eq!(totals(&inventory), wanted, "{from:?} {to:?}");
        for slot in [Slot::Potion, Slot::Food] {
            let worn = inventory.equipped(slot);
            assert!(worn.is_none_or(|item| item.count <= WORN_STACK));
            assert!(worn.is_none_or(|item| item.def().slot == Some(slot)));
        }
    }
}

#[test]
fn a_potion_is_drunk_when_its_spell_leaves() {
    let (mut game, player) = hurt();
    wear(&mut game, player, POTION, ItemId::HealingPotion, 2);
    let before = game.health(player);

    drink(&mut game, player, SpellId::HealingDraught);
    assert!(game.health(player) >= before + 200.0);
    assert_eq!(count_at(&game, player, POTION), 1);

    // Still waiting: nothing is spent.
    drink(&mut game, player, SpellId::HealingDraught);
    assert_eq!(count_at(&game, player, POTION), 1);

    game.seconds(31.0);
    drink(&mut game, player, SpellId::HealingDraught);
    assert_eq!(game.get::<Inventory>(player).equipped(Slot::Potion), None);
}

#[test]
fn a_potion_that_does_not_leave_is_not_spent() {
    let (mut game, player) = hurt();
    wear(&mut game, player, POTION, ItemId::FireVial, 3);

    drink(&mut game, player, SpellId::FireFlask);
    assert!(game.has::<Casting>(player));
    assert_eq!(count_at(&game, player, POTION), 3, "not before");

    game.apply(player, StatusId::Stunned.def());
    game.seconds(1.0);
    assert_eq!(count_at(&game, player, POTION), 3, "interrupted");

    game.seconds(30.0);
    drink(&mut game, player, SpellId::FireFlask);
    // Taken off while it was being thrown.
    let taken = game
        .inventory(player)
        .take_from(POTION, ItemId::FireVial)
        .expect("worn");
    game.seconds(1.0);
    assert!(!game.has::<Casting>(player));
    assert!(game.get::<Cooldowns>(player).is_ready(SpellId::FireFlask));

    assert!(game.inventory(player).put(POTION, taken));
    let worn = count_at(&game, player, POTION);
    drink(&mut game, player, SpellId::FireFlask);
    game.seconds(1.0);
    assert_eq!(count_at(&game, player, POTION), worn - 1);
}

#[test]
fn a_potion_in_the_bag_cannot_be_thrown() {
    let (mut game, player) = hurt();
    let bag = carry(&mut game, player, ItemId::HealingPotion, 3);
    let before = game.health(player);
    // As a person asks for it: the order is checked against what is worn.
    let aim = Aim {
        point: START,
        second_point: None,
        unit: None,
    };
    game.command(PlayerCommand::Cast {
        spell: SpellId::HealingDraught,
        aim,
    });
    game.steps(3);
    assert!(game.health(player) < before + 100.0);
    assert_eq!(count_at(&game, player, bag), 3);
}

#[test]
fn one_food_at_a_time_and_not_while_fighting() {
    let mut game = Game::new();
    let player = game.player();
    let health = game.full_health(player);
    wear(&mut game, player, FOOD, ItemId::MushroomSoup, 3);

    eat(&mut game, ItemId::MushroomSoup);
    assert!(game.has_status(player, StatusId::SoupFed.def()));
    assert!((game.full_health(player) - health * 1.08).abs() < 1.0);
    assert_eq!(count_at(&game, player, FOOD), 2);

    game.seconds(10.0);
    eat(&mut game, ItemId::MushroomSoup);
    let statuses = game.get::<Statuses>(player);
    let (_, left) = statuses.lasting().next().expect("it is saved");
    assert!(left > 1198.0, "renewed: {left}");
    assert_eq!(statuses.level_of(StatusId::SoupFed.def()), 1);

    assert!(
        game.inventory(player)
            .take_from(FOOD, ItemId::MushroomSoup)
            .is_some()
    );
    wear(&mut game, player, FOOD, ItemId::HunterStew, 2);
    game.set(player, InCombat::default());
    eat(&mut game, ItemId::HunterStew);
    assert!(!game.has_status(player, StatusId::StewFed.def()));
    assert_eq!(count_at(&game, player, FOOD), 2);

    game.seconds(30.0);
    eat(&mut game, ItemId::HunterStew);
    assert!(game.has_status(player, StatusId::StewFed.def()));
    assert!(!game.has_status(player, StatusId::SoupFed.def()));
}

#[test]
fn a_food_comes_back_from_a_save_but_not_from_death() {
    let mut statuses = Statuses::default();
    statuses.restore(StatusId::BreadFed, 600.0);
    let lasting: Vec<_> = statuses.lasting().collect();
    assert_eq!(lasting, [(StatusId::BreadFed, 600.0)]);

    let mut game = Game::new();
    let player = game.player();
    game.apply(player, StatusId::SoupFed.def());
    game.set_health(player, 0.0);
    game.set(player, drago_rules::combat::damage::Dead);
    game.steps(3);
    game.respawn(player);
    game.steps(2);
    assert!(!game.has_status(player, StatusId::SoupFed.def()));
}
