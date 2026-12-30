mod common;

use common::Game;
use drago_rules::{
    actors::player::PlayerCommand,
    gold::Gold,
    items::{
        catalog::{ItemId, NpcId, Rune, Slot},
        crafting::{AtCrafter, craft},
        inventory::{Inventory, Item, Place},
    },
    world::grid::Map,
};

fn item_at(inventory: &Inventory, place: Place) -> Option<Item> {
    inventory
        .items()
        .find_map(|(found, item)| (found == place).then_some(item))
}

#[test]
fn socket_is_per_item_consumes_the_rune_and_cannot_be_repeated() {
    let mut inventory = Inventory::empty();
    assert!(inventory.add(Item::new(ItemId::RunicSabre)));
    assert!(inventory.add(Item::new(Rune::Fire.item())));

    assert!(inventory.set_rune(Place::Bag(0), Place::Bag(1), false));
    assert_eq!(
        item_at(&inventory, Place::Bag(0)).unwrap().rune,
        Some(Rune::Fire)
    );
    assert!(item_at(&inventory, Place::Bag(1)).is_none());
    assert!(!inventory.set_rune(Place::Bag(0), Place::Bag(1), false));
    assert!(!inventory.set_rune(Place::Bag(0), Place::Bag(0), true));
}

#[test]
fn rune_must_be_valid_and_weapon_must_be_runic() {
    let mut inventory = Inventory::empty();
    assert!(inventory.add(Item::new(ItemId::WoodenSword)));
    assert!(inventory.add(Item::new(ItemId::Axe)));
    assert!(inventory.add(Item::new(Rune::Stone.item())));
    assert!(!inventory.set_rune(Place::Bag(0), Place::Bag(2), false));
    assert!(!inventory.set_rune(Place::Bag(1), Place::Bag(2), false));
    assert_eq!(
        item_at(&inventory, Place::Bag(2)).unwrap().id,
        Rune::Stone.item()
    );
}

#[test]
fn replacement_requires_an_existing_rune_and_keeps_weapon_identity() {
    let mut inventory = Inventory::empty();
    let mut weapon = Item::new(ItemId::RunicRod);
    weapon.rune = Some(Rune::Fire);
    assert!(inventory.add(weapon));
    assert!(inventory.add(Item::new(Rune::Holy.item())));

    assert!(!inventory.set_rune(Place::Bag(0), Place::Bag(1), false));
    assert!(inventory.set_rune(Place::Bag(0), Place::Bag(1), true));
    let replaced = item_at(&inventory, Place::Bag(0)).unwrap();
    assert_eq!(replaced.id, ItemId::RunicRod);
    assert_eq!(replaced.rune, Some(Rune::Holy));
    assert!(item_at(&inventory, Place::Bag(1)).is_none());
}

#[test]
fn every_rune_goes_in_a_weapon() {
    for rune in Rune::ALL {
        let mut inventory = Inventory::empty();
        assert!(inventory.add(Item::new(ItemId::RunicCrook)));
        assert!(inventory.add(Item::new(rune.item())));
        assert!(inventory.set_rune(Place::Bag(0), Place::Bag(1), false));
        let weapon = item_at(&inventory, Place::Bag(0)).unwrap();
        assert_eq!(weapon.rune, Some(rune));
    }
}

#[test]
fn rune_accessor_only_reports_the_weapon_in_hand_on_foot() {
    let mut inventory = Inventory::empty();
    let mut weapon = Item::new(ItemId::RunicLongbow);
    weapon.rune = Some(Rune::Stone);
    assert!(inventory.put(Place::Equipped(Slot::Weapon), weapon));

    assert_eq!(inventory.weapon_rune(false), Some(Rune::Stone));
    assert_eq!(inventory.weapon_rune(true), None);
    assert_eq!(inventory.weapon_item().unwrap().id, ItemId::RunicLongbow);
}

#[test]
fn oreste_gives_every_runic_weapon_and_rune() {
    let items = ItemId::ALL
        .into_iter()
        .filter(|item| item.is_runic())
        .chain(Rune::ALL.map(Rune::item));
    for item in items {
        let result = craft(
            &Inventory::empty(),
            Gold::default(),
            item,
            NpcId::FreeCrafter,
            None,
        );
        assert!(result.is_ok(), "{item:?}");
    }
}

#[test]
fn socket_command_works_and_replacement_is_oreste_only() {
    let mut game = Game::with_city();
    let player = game.player();
    *game.inventory(player) = Inventory::empty();
    game.inventory(player).add(Item::new(ItemId::RunicSabre));
    game.inventory(player).add(Item::new(Rune::Fire.item()));
    game.command(PlayerCommand::SocketRune {
        weapon: Place::Bag(0),
        rune: Place::Bag(1),
    });
    // Local commands are delivered after this frame's fixed update.
    game.steps(2);
    assert_eq!(
        item_at(&game.get::<Inventory>(player), Place::Bag(0))
            .unwrap()
            .rune,
        Some(Rune::Fire)
    );

    game.inventory(player).add(Item::new(Rune::Holy.item()));
    game.command(PlayerCommand::ReplaceRune {
        weapon: Place::Bag(0),
        rune: Place::Bag(1),
    });
    game.steps(2);
    assert_eq!(
        item_at(&game.get::<Inventory>(player), Place::Bag(0))
            .unwrap()
            .rune,
        Some(Rune::Fire),
        "replacement without Oreste is rejected"
    );
    let city = game.resource::<Map>().city.unwrap();
    game.place(player, city.place_of(NpcId::FreeCrafter).unwrap());
    game.set(player, AtCrafter(NpcId::FreeCrafter));
    game.command(PlayerCommand::ReplaceRune {
        weapon: Place::Bag(0),
        rune: Place::Bag(1),
    });
    game.steps(2);
    let expected_rune = if cfg!(debug_assertions) {
        Rune::Holy
    } else {
        Rune::Fire
    };
    assert_eq!(
        item_at(&game.get::<Inventory>(player), Place::Bag(0))
            .unwrap()
            .rune,
        Some(expected_rune),
        "Oreste replacement is only available in debug builds"
    );
    assert_eq!(
        item_at(&game.get::<Inventory>(player), Place::Bag(1)).map(|rune| rune.id),
        (!cfg!(debug_assertions)).then_some(Rune::Holy.item()),
        "release builds keep the replacement rune in the bag"
    );
}
