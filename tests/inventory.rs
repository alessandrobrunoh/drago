//! Items are never lost, never doubled and never where they do not belong.

mod common;

use bevy::prelude::*;
use common::{Game, START};
use drago::{
    actors::{Position, Speed, player::PlayerCommand},
    combat::{
        cast::Cooldowns,
        damage::{Health, Power},
        spells::SpellId,
    },
    config::BAG_SLOTS,
    items::{
        catalog::{ItemId, Slot},
        chest::Chest,
        drops::GroundItem,
        inventory::{Inventory, Item, Place, SpellKey},
    },
};

const WEAPON: Place = Place::Equipped(Slot::Weapon);

fn open_chest() -> Chest {
    let mut chest = Chest {
        is_unlocked: true,
        ..default()
    };
    chest.items[0] = Some(Item::new(ItemId::DragonSpear));
    chest.open_window();
    chest
}

fn count(inventory: &Inventory, chest: &Chest) -> usize {
    let bag = (0..BAG_SLOTS).map(Place::Bag);
    let worn = Slot::ALL.map(Place::Equipped);
    let kept = (0..chest.items.len()).map(Place::Chest);
    bag.chain(worn)
        .chain(kept)
        .filter(|place| inventory.get(*place, chest).is_some())
        .count()
}

#[test]
fn an_item_goes_only_where_it_fits() {
    let mut inventory = Inventory::default();
    let mut chest = Chest::default();
    let before = count(&inventory, &chest);
    let helmet = Place::Equipped(Slot::Helmet);

    // The bow is not a helmet, and the helmet is not a weapon.
    assert!(!inventory.swap(Place::Bag(0), helmet, &mut chest));
    assert!(!inventory.swap(helmet, WEAPON, &mut chest));
    // A helmet cannot take the place of the bow that would go on the head.
    assert!(!inventory.swap(helmet, Place::Bag(0), &mut chest));
    assert!(!inventory.swap(Place::Bag(0), Place::Bag(BAG_SLOTS), &mut chest));
    assert!(!inventory.swap(Place::Bag(5), Place::Bag(6), &mut chest));

    assert_eq!(count(&inventory, &chest), before);
    assert_eq!(inventory.weapon(), Some(ItemId::Sword));
}

#[test]
fn changing_weapon_changes_its_three_spells() {
    let mut inventory = Inventory::default();
    let mut chest = Chest::default();
    let spells = |inventory: &Inventory| {
        [SpellKey::Q, SpellKey::W, SpellKey::E].map(|key| inventory.spell(key).unwrap())
    };
    let sword = spells(&inventory);
    assert!(inventory.swap(Place::Bag(0), WEAPON, &mut chest));
    let bow = spells(&inventory);
    assert!(sword.iter().zip(&bow).all(|(a, b)| a != b));
    assert_eq!(bow[0], SpellId::Arrow);
    let old = inventory.get(Place::Bag(0), &chest).unwrap();
    assert_eq!(old.id, ItemId::Sword, "the two weapons swap places");
}

#[test]
fn the_other_pieces_offer_a_choice() {
    let mut inventory = Inventory::default();
    assert_eq!(inventory.spell(SpellKey::R), Some(SpellId::Purify));
    inventory.choose_spell(Place::Equipped(Slot::Helmet), 1);
    assert_eq!(inventory.spell(SpellKey::R), Some(SpellId::WarCry));
    inventory.choose_spell(Place::Equipped(Slot::Helmet), 7);
    assert_eq!(inventory.spell(SpellKey::R), Some(SpellId::WarCry));
}

#[test]
fn the_chest_works_only_while_it_is_open() {
    let mut inventory = Inventory::default();
    let mut chest = open_chest();
    chest.close_window();
    assert!(!inventory.swap(Place::Chest(0), Place::Bag(9), &mut chest));

    chest.open_window();
    let before = count(&inventory, &chest);
    assert!(inventory.swap(Place::Chest(0), Place::Bag(9), &mut chest));
    assert_eq!(count(&inventory, &chest), before);
    assert_eq!(chest.items[0], None);
}

#[test]
fn a_locked_chest_does_not_open() {
    let mut chest = Chest::default();
    assert!(!chest.open_window());
    assert!(!chest.is_window_open);
}

#[test]
fn a_full_bag_refuses_items() {
    let mut inventory = Inventory::default();
    while inventory.first_free().is_some() {
        assert!(inventory.add(Item::new(ItemId::PlateBoots)));
    }
    assert!(!inventory.add(Item::new(ItemId::PlateBoots)));
    assert_eq!(count(&inventory, &Chest::default()), BAG_SLOTS + 4);
}

#[test]
fn swapping_pieces_does_not_reset_the_cooldown() {
    let mut game = Game::new();
    let player = game.player();
    game.cast(player, SpellId::Slash, START + Vec2::X, None);
    game.seconds(0.4);
    let before = game.get::<Cooldowns>(player).remaining(SpellId::Slash);
    assert!(before > 1.0);

    for _ in 0..2 {
        let mut chest = Chest::default();
        let mut inventory = game.resource_mut::<Inventory>();
        assert!(inventory.swap(Place::Bag(0), WEAPON, &mut chest));
        game.steps(2);
    }
    assert_eq!(game.resource::<Inventory>().weapon(), Some(ItemId::Sword));
    let after = game.get::<Cooldowns>(player).remaining(SpellId::Slash);
    assert!(after > 0.9 && after < before, "{before} {after}");
}

#[test]
fn equipment_changes_health_power_and_speed() {
    let mut game = Game::new();
    let player = game.player();
    let close = |a: f32, b: f32| assert!((a - b).abs() < 0.001, "{a} {b}");
    // Leather helmet, jacket and boots.
    close(game.get::<Health>(player).max, 1180.0);
    close(game.get::<Power>(player).0, 1.15);
    close(game.get::<Speed>(player).0, 4.4);

    let mut chest = Chest::default();
    let mut inventory = game.resource_mut::<Inventory>();
    inventory.add(Item::new(ItemId::PlateArmor));
    assert!(inventory.swap(Place::Bag(2), Place::Equipped(Slot::Armor), &mut chest));
    game.steps(2);
    close(game.get::<Health>(player).max, 1380.0);
    close(game.get::<Power>(player).0, 1.05);
    assert_eq!(game.health(player), 1180.0, "a new piece does not heal");
}

#[test]
fn an_item_on_the_ground_is_reached_and_picked_up() {
    let mut game = Game::new();
    let item = game
        .app
        .world_mut()
        .spawn((
            GroundItem(Item::new(ItemId::PlateHelmet)),
            Position(START + Vec2::X * 6.0),
        ))
        .id();
    game.command(PlayerCommand::PickUp(item));
    game.seconds(2.0);
    let chest = Chest::default();
    let picked = game.resource::<Inventory>().get(Place::Bag(2), &chest);
    assert_eq!(picked.map(|item| item.id), Some(ItemId::PlateHelmet));
    assert!(game.app.world().get_entity(item).is_err());
}

#[test]
fn an_item_stays_on_the_ground_when_the_bag_is_full() {
    let mut game = Game::new();
    let mut inventory = game.resource_mut::<Inventory>();
    while inventory.add(Item::new(ItemId::PlateBoots)) {}
    let item = game
        .app
        .world_mut()
        .spawn((GroundItem(Item::new(ItemId::PlateHelmet)), Position(START)))
        .id();
    game.command(PlayerCommand::PickUp(item));
    game.seconds(0.5);
    assert!(game.app.world().get_entity(item).is_ok());
}
