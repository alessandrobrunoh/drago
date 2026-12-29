//! The load of a person: what counts, and how much it slows down.

mod common;

use bevy::prelude::*;
use common::{Game, START};
use drago_rules::{
    actors::{Position, player::PlayerCommand},
    battle::Team,
    combat::damage::Health,
    items::{
        catalog::{ItemId, Slot},
        inventory::{Inventory, Item, Place, burden, carry_limit},
    },
    mounts::Riding,
};

/// A bag with so many kilograms of stone, at one kilogram a piece.
fn stones(mut kilograms: u32) -> Inventory {
    let mut inventory = Inventory::empty();
    let mut slot = 0;
    while kilograms > 0 {
        let count = kilograms.min(99) as u8;
        assert!(inventory.put(Place::Bag(slot), Item::stack(ItemId::Limestone, count)));
        kilograms -= u32::from(count);
        slot += 1;
    }
    inventory
}

/// Tiles walked in a second by a guest who carries so much.
fn walked(inventory: Inventory, animal: Option<ItemId>, team: Option<Team>) -> f32 {
    let mut game = Game::new();
    let guest = game.guest(1, START);
    let mut inventory = inventory;
    if let Some(animal) = animal {
        assert!(inventory.put(Place::Equipped(Slot::Mount), Item::new(animal)));
    }
    game.set(guest, inventory);
    game.steps(2);
    if let Some(animal) = animal {
        let health = Health::full(animal.def().mount.expect("a mount").health);
        game.set(guest, Riding { animal, health });
    }
    if let Some(team) = team {
        game.set(guest, team);
    }
    game.steps(2);
    let target = START + Vec2::new(40.0, 0.0);
    game.command_from(guest, PlayerCommand::MoveTo(target));
    game.seconds(1.0);
    game.get::<Position>(guest).0.distance(START)
}

fn share(kilograms: u32, animal: Option<ItemId>) -> f32 {
    walked(stones(kilograms), animal, None) / walked(stones(0), animal, None)
}

#[test]
fn the_speed_follows_the_table_of_the_draft() {
    let table = [
        (100, 1.0),
        (120, 0.93),
        (150, 0.825),
        (200, 0.65),
        (250, 0.475),
        (300, 0.3),
        (400, 0.3),
    ];
    for (kilograms, left) in table {
        let burdened = burden(kilograms as f32, carry_limit(None));
        assert!((burdened - left).abs() < 1e-4, "{kilograms} kg");
        let walked = share(kilograms, None);
        assert!((walked - left).abs() < 0.02, "{kilograms} kg: {walked}");
    }
}

#[test]
fn in_the_saddle_the_animal_carries_more() {
    for (animal, limit) in [
        (ItemId::FrostWolf, 150),
        (ItemId::VharokCub, 200),
        (ItemId::Horse, 250),
    ] {
        assert_eq!(carry_limit(Some(animal)), limit as f32);
        assert!((share(limit, Some(animal)) - 1.0).abs() < 0.02);
        // Fifty kilograms over, as on foot.
        let over = share(limit + 50, Some(animal));
        assert!((over - 0.825).abs() < 0.02, "{animal:?}: {over}");
    }
}

#[test]
fn in_the_arena_the_weight_does_not_count() {
    let loaded = walked(stones(300), None, Some(Team::Blue));
    let light = walked(stones(0), None, Some(Team::Blue));
    assert!((loaded - light).abs() < 0.01);
}

#[test]
fn everything_but_the_mount_that_one_wears_counts() {
    let mut inventory = Inventory::empty();
    for (slot, id) in [
        (Slot::Weapon, ItemId::RunicSabre),
        (Slot::Helmet, ItemId::PlateHelmet),
        (Slot::Armor, ItemId::PlateArmor),
        (Slot::Shoes, ItemId::PlateBoots),
        (Slot::Tool, ItemId::Axe),
        (Slot::Mount, ItemId::Horse),
    ] {
        assert!(inventory.put(Place::Equipped(slot), Item::new(id)));
    }
    // The full set of the draft: it never slows down.
    assert_eq!(inventory.carried_weight(), 37.0);
    assert!(inventory.put(Place::Bag(0), Item::new(ItemId::Horse)));
    assert!(inventory.put(Place::Vault(0), Item::stack(ItemId::Limestone, 99)));
    assert_eq!(inventory.carried_weight(), 57.0);
}
