//! The crafters of the city: what they ask for, what they give and to whom.

mod common;

use bevy::prelude::*;
use common::{Game, START};
use drago_rules::{
    actors::{
        Player,
        player::{Order, PlayerCommand},
    },
    combat::damage::Dead,
    config::{SCALES, WALK_AWAY},
    gold::{Gold, GoldReason, Ledger},
    items::{
        catalog::{ItemId, NpcId},
        chest::Chest,
        crafting::{AtCrafter, Refusal, craft},
        inventory::{Inventory, Item, Place, Signature},
    },
    world::{grid::Map, random::Rng},
};

fn place_of(game: &Game, crafter: NpcId) -> Vec2 {
    let city = game.resource::<Map>().city.expect("a city");
    city.place_of(crafter).expect("the crafter lives here")
}

/// Anna, with the window of a crafter open and these materials in the bag.
fn customer(crafter: NpcId, materials: &[(ItemId, u8)]) -> (Game, Entity) {
    let mut game = Game::with_city();
    let place = place_of(&game, crafter);
    let anna = game.guest(1, place.move_towards(START, 1.0));
    let name = "Anna".to_owned();
    game.set(anna, Player { id: 1, name });
    for (material, count) in materials {
        let pile = Item::stack(*material, *count);
        assert!(game.inventory(anna).add(pile));
    }
    game.steps(2);
    game.command_from(anna, PlayerCommand::Talk(crafter));
    game.steps(3);
    assert!(game.has::<AtCrafter>(anna));
    (game, anna)
}

/// Asks for an item. Returns whether the bag changed.
fn ask(game: &mut Game, player: Entity, item: ItemId) -> bool {
    let before = game.get::<Inventory>(player);
    game.command_from(player, PlayerCommand::Craft(item));
    game.steps(2);
    game.get::<Inventory>(player) != before
}

/// The only item of this kind that a player owns.
fn owned(game: &Game, player: Entity, id: ItemId) -> Item {
    let inventory = game.get::<Inventory>(player);
    let mut same = inventory.items().filter(|(_, item)| item.id == id);
    let (_, item) = same.next().expect("one of them");
    assert_eq!(same.next(), None);
    item
}

#[test]
fn the_free_crafter_asks_for_nothing() {
    let mut game = Game::with_city();
    let player = game.player();
    game.command(PlayerCommand::Talk(NpcId::FreeCrafter));
    game.steps(10);
    assert!(!game.has::<AtCrafter>(player), "still too far");
    game.seconds(2.0);
    let AtCrafter(crafter) = game.get(player);
    assert_eq!(crafter, NpcId::FreeCrafter);
    assert_eq!(game.get::<Order>(player), Order::None);

    // The best one too, and even from a bag without materials.
    for item in [ItemId::PlateHelmet, ItemId::DragonSpear3] {
        assert!(ask(&mut game, player, item));
        // Nobody has a name in single player, but it was crafted all the same.
        let signature = owned(&game, player, item).created_by;
        assert_eq!(signature.expect("a signature").name(), "");
    }
}

#[test]
fn the_other_crafter_takes_the_materials_and_signs() {
    let (mut game, anna) = customer(
        NpcId::Crafter,
        &[(ItemId::Copper, 7), (ItemId::LightWood, 3)],
    );
    assert!(!ask(&mut game, anna, ItemId::PlateHelmet), "one is missing");

    assert!(game.inventory(anna).add(Item::new(ItemId::Copper)));
    // The materials must be of the same tier.
    assert!(!ask(&mut game, anna, ItemId::PlateHelmet2));
    assert!(ask(&mut game, anna, ItemId::PlateHelmet));
    let helmet = owned(&game, anna, ItemId::PlateHelmet);
    assert_eq!(helmet.created_by.unwrap().name(), "Anna");
    let inventory = game.inventory(anna);
    assert_eq!(inventory.count(ItemId::Copper), 0);
    assert_eq!(inventory.count(ItemId::LightWood), 1);
    assert!(!ask(&mut game, anna, ItemId::PlateHelmet));
}

#[test]
fn metal_and_wood_decide_the_tier_of_the_spear() {
    let (mut game, anna) = customer(
        NpcId::Crafter,
        &[
            (ItemId::DragonScale, SCALES),
            (ItemId::Iron, 8),
            (ItemId::DarkWood, 4),
        ],
    );
    assert!(!ask(&mut game, anna, ItemId::DragonSpear));
    assert!(!ask(&mut game, anna, ItemId::DragonSpear3));
    assert!(ask(&mut game, anna, ItemId::DragonSpear2));
    owned(&game, anna, ItemId::DragonSpear2);
    let inventory = game.inventory(anna);
    for material in [ItemId::DragonScale, ItemId::Iron, ItemId::DarkWood] {
        assert_eq!(inventory.count(material), 0);
    }
}

#[test]
fn a_full_bag_loses_nothing() {
    let with = |ore, wood| {
        let mut inventory = Inventory::empty();
        assert!(inventory.add(Item::stack(ItemId::Copper, ore)));
        assert!(inventory.add(Item::stack(ItemId::LightWood, wood)));
        while inventory.add(Item::new(ItemId::PlateBoots)) {}
        inventory
    };
    let helmet = ItemId::PlateHelmet;
    let refusal = |bag: &Inventory, crafter| craft(bag, Gold(0), helmet, crafter, None).err();
    // Something is left of both piles.
    let full = with(9, 3);
    assert_eq!(refusal(&full, NpcId::Crafter), Some(Refusal::FullBag));
    // The materials that go away leave their place.
    let exact = with(8, 3);
    assert_eq!(refusal(&exact, NpcId::Crafter), None);
    assert_eq!(refusal(&exact, NpcId::FreeCrafter), Some(Refusal::FullBag));

    let (mut game, anna) = customer(NpcId::Crafter, &[]);
    *game.inventory(anna) = full;
    assert!(!ask(&mut game, anna, helmet));
}

#[test]
fn only_what_has_a_recipe_is_crafted() {
    let (mut game, anna) = customer(NpcId::FreeCrafter, &[]);
    for item in [ItemId::Copper, ItemId::DragonScale] {
        assert!(!ask(&mut game, anna, item), "{item:?}");
    }
}

#[test]
fn only_the_free_crafter_gives_the_animals() {
    let animals = [ItemId::Horse, ItemId::FrostWolf, ItemId::VharokCub];
    let (mut game, anna) = customer(NpcId::Crafter, &[]);
    for animal in animals {
        assert!(!ask(&mut game, anna, animal), "{animal:?}");
    }
    let (mut game, anna) = customer(NpcId::FreeCrafter, &[]);
    for animal in animals {
        assert!(ask(&mut game, anna, animal), "{animal:?}");
    }
    let cub = owned(&game, anna, ItemId::VharokCub);
    assert_eq!(cub.created_by, None);
}

#[test]
fn only_the_free_crafter_gives_the_elixir() {
    for crafter in [NpcId::Crafter, NpcId::Stableman] {
        let (mut game, anna) = customer(crafter, &[]);
        game.set(anna, Gold(5000));
        assert!(!ask(&mut game, anna, ItemId::FameElixir), "{crafter:?}");
    }
    let (mut game, anna) = customer(NpcId::FreeCrafter, &[]);
    for count in [1, 2] {
        assert!(ask(&mut game, anna, ItemId::FameElixir));
        let elixir = owned(&game, anna, ItemId::FameElixir);
        assert_eq!((elixir.count, elixir.created_by), (count, None), "one pile");
    }
}

#[test]
fn the_stableman_sells_horses_for_gold() {
    let (mut game, anna) = customer(NpcId::Stableman, &[]);
    let spent = |game: &Game| game.resource::<Ledger>().total(GoldReason::Shops);
    *game.inventory(anna) = Inventory::empty();
    game.set(anna, Gold(399));
    assert!(ask(&mut game, anna, ItemId::Horse));
    assert_eq!(owned(&game, anna, ItemId::Horse).created_by, None);
    assert_eq!(game.get::<Gold>(anna), Gold(199));
    assert_eq!(spent(&game), 200, "it left the game");
    assert!(!ask(&mut game, anna, ItemId::Horse), "one is missing");
    assert_eq!(game.get::<Gold>(anna), Gold(199));

    // He has nothing else, not even for who has a lot.
    game.set(anna, Gold(5000));
    for item in [ItemId::FrostWolf, ItemId::VharokCub, ItemId::Axe] {
        assert!(!ask(&mut game, anna, item), "{item:?}");
    }

    // Who has no room for it does not pay.
    while game.inventory(anna).add(Item::new(ItemId::PlateBoots)) {}
    assert!(!ask(&mut game, anna, ItemId::Horse));
    assert_eq!(game.get::<Gold>(anna), Gold(5000));
    assert_eq!(spent(&game), 200);
    let refusal =
        |bag: &Inventory, gold| craft(bag, Gold(gold), ItemId::Horse, NpcId::Stableman, None).err();
    let full = game.get::<Inventory>(anna);
    assert_eq!(refusal(&full, 200), Some(Refusal::FullBag));
    assert_eq!(refusal(&Inventory::empty(), 199), Some(Refusal::NoGold));
    assert_eq!(refusal(&Inventory::empty(), 200), None);
}

#[test]
fn nobody_crafts_without_the_window() {
    let (mut game, anna) = customer(NpcId::FreeCrafter, &[]);
    let near = place_of(&game, NpcId::FreeCrafter).move_towards(START, 1.0);

    game.place(anna, near + Vec2::X * (WALK_AWAY - 1.1));
    game.steps(2);
    assert!(game.has::<AtCrafter>(anna));
    game.place(anna, near + Vec2::X * (WALK_AWAY - 0.9));
    game.steps(2);
    assert!(!game.has::<AtCrafter>(anna));
    assert!(!ask(&mut game, anna, ItemId::Axe));

    let open = |game: &mut Game| {
        game.place(anna, near);
        game.command_from(anna, PlayerCommand::Talk(NpcId::FreeCrafter));
        game.steps(3);
        assert!(game.has::<AtCrafter>(anna));
    };
    open(&mut game);
    game.command_from(anna, PlayerCommand::CloseCrafter);
    game.steps(2);
    assert!(!game.has::<AtCrafter>(anna));
    assert!(!ask(&mut game, anna, ItemId::Axe));

    open(&mut game);
    game.set_health(anna, 0.0);
    game.steps(2);
    assert!(game.has::<Dead>(anna) && !game.has::<AtCrafter>(anna));
    assert!(!ask(&mut game, anna, ItemId::Axe));
}

#[test]
fn the_signature_stays_when_the_item_changes_hands() {
    let signature = Signature::new("Anna");
    let crafted = craft(
        &Inventory::empty(),
        Gold(0),
        ItemId::Axe,
        NpcId::FreeCrafter,
        signature,
    );
    let (mut anna, _) = crafted.unwrap();
    let mut bruno = Inventory::empty();
    let mut chest = Chest::default();
    let (bag, inside) = (Place::Bag(0), Place::Chest(0));
    assert!(anna.swap(bag, inside, Some(&mut chest)));
    assert!(bruno.swap(inside, bag, Some(&mut chest)));
    assert_eq!(bruno.get(bag, &chest).unwrap().created_by, signature);

    // Nobody crafted what the dragon leaves.
    chest.refill(&mut Rng::new(7));
    let found: Vec<Item> = chest.items.into_iter().flatten().collect();
    assert!(found.len() >= 3);
    assert!(found.iter().all(|item| item.created_by.is_none()));
}
