//! Items are never lost, never doubled and never where they do not belong.

mod common;

use bevy::prelude::*;
use bevy_replicon::postcard;
use common::{Game, START};
use drago_rules::{
    actors::player::PlayerCommand,
    combat::{cast::Cooldowns, damage::Health, fight::InCombat, spells::SpellId, stats::Sheet},
    config::{BAG_SLOTS, STACK},
    items::{
        catalog::{ItemId, Slot},
        chest::Chest,
        inventory::{Inventory, Item, Place, SpellKey, source_of},
        rarity::Rarity,
    },
};

const WEAPON: Place = Place::Equipped(Slot::Weapon);

fn open_chest() -> Chest {
    let mut chest = Chest {
        is_unlocked: true,
        ..default()
    };
    chest.items[0] = Some(Item::new(ItemId::RunicRod));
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
    let chest = Chest::default();
    let before = count(&inventory, &chest);
    let helmet = Place::Equipped(Slot::Helmet);

    // The bow is not a helmet, and the helmet is not a weapon.
    assert!(!inventory.swap(Place::Bag(0), helmet, None));
    assert!(!inventory.swap(helmet, WEAPON, None));
    // A helmet cannot take the place of the bow that would go on the head.
    assert!(!inventory.swap(helmet, Place::Bag(0), None));
    assert!(!inventory.swap(Place::Bag(0), Place::Bag(BAG_SLOTS), None));
    assert!(!inventory.swap(Place::Bag(5), Place::Bag(6), None));

    assert_eq!(count(&inventory, &chest), before);
    assert_eq!(inventory.weapon(), Some(ItemId::RunicSabre));
}

#[test]
fn changing_weapon_changes_its_three_spells() {
    let mut inventory = Inventory::default();
    let spells = |inventory: &Inventory| {
        [SpellKey::Q, SpellKey::W, SpellKey::E].map(|key| inventory.spell(key, false).unwrap())
    };
    let sword = spells(&inventory);
    assert!(inventory.swap(Place::Bag(0), WEAPON, None));
    let bow = spells(&inventory);
    assert!(sword.iter().zip(&bow).all(|(a, b)| a != b));
    assert_eq!(bow[0], SpellId::RunicFan);
    let old = inventory.get(Place::Bag(0), &Chest::default()).unwrap();
    assert_eq!(old.id, ItemId::RunicSabre, "the two weapons swap places");
}

#[test]
fn the_other_pieces_offer_a_choice() {
    let mut inventory = Inventory::default();
    assert_eq!(
        inventory.spell(SpellKey::R, false),
        Some(SpellId::VitalShield)
    );
    inventory.choose_spell(Place::Equipped(Slot::Helmet), SpellId::Concentration);
    assert_eq!(
        inventory.spell(SpellKey::R, false),
        Some(SpellId::Concentration)
    );
    inventory.choose_spell(Place::Equipped(Slot::Helmet), SpellId::Slash);
    assert_eq!(
        inventory.spell(SpellKey::R, false),
        Some(SpellId::Concentration)
    );

    let mut sword = Item::new(ItemId::RunicSabre);
    assert!(sword.choose(SpellId::RunicDance));
    assert!(sword.choose(SpellId::RunicSpin));
    assert!(!sword.choose(SpellId::VitalShield));
    assert_eq!(sword.spell(0), Some(SpellId::RunicSpin));
    assert_eq!(sword.spell(1), Some(SpellId::RunicDance));
}

#[test]
fn the_chest_works_only_while_it_is_open() {
    let mut inventory = Inventory::default();
    let mut chest = open_chest();
    let before = count(&inventory, &chest);
    assert!(!inventory.swap(Place::Chest(0), Place::Bag(9), None));
    assert!(inventory.swap(Place::Chest(0), Place::Bag(9), Some(&mut chest)));
    assert_eq!(count(&inventory, &chest), before);
    assert_eq!(chest.items[0], None);
}

#[test]
fn a_full_bag_refuses_items() {
    let mut inventory = Inventory::default();
    while inventory.first_free().is_some() {
        assert!(inventory.add(Item::new(ItemId::PlateBoots)));
    }
    assert!(!inventory.add(Item::new(ItemId::PlateBoots)));
    assert_eq!(count(&inventory, &Chest::default()), BAG_SLOTS + 5);
}

#[test]
fn a_wooden_sword_never_leaves_its_owner() {
    let sword = Item::new(ItemId::WoodenSword);
    let mut inventory = Inventory::empty();
    assert!(inventory.arm() && !inventory.arm());
    assert_eq!(inventory.weapon(), Some(ItemId::WoodenSword));
    let mut chest = Chest {
        is_unlocked: true,
        ..default()
    };
    for to in [Place::Bag(0), Place::Vault(0), Place::Chest(0)] {
        assert!(!inventory.swap(WEAPON, to, Some(&mut chest)), "{to:?}");
    }
    assert!(!inventory.put(Place::Bag(0), sword));
    assert!(!inventory.discard(WEAPON, ItemId::WoodenSword));
    assert!(inventory.lose_all().is_empty());

    // Another weapon takes its place, and it is gone.
    assert!(inventory.add(Item::new(ItemId::RunicLongbow)));
    assert!(!inventory.swap(WEAPON, Place::Bag(0), None));
    assert!(inventory.swap(Place::Bag(0), WEAPON, None));
    let left: Vec<_> = inventory.items().collect();
    assert_eq!(left, [(WEAPON, Item::new(ItemId::RunicLongbow))]);

    // A weapon in the bag is enough not to get another one.
    assert!(inventory.swap(WEAPON, Place::Bag(3), None));
    assert!(!inventory.arm());
    assert_eq!(inventory.weapon(), None);
}

/// Pieces in each pile of wood of the bag.
fn piles(inventory: &Inventory) -> Vec<u8> {
    inventory
        .items()
        .filter(|(_, item)| item.id == ItemId::LightWood)
        .map(|(_, item)| item.count)
        .collect()
}

#[test]
fn pieces_of_a_material_share_a_place() {
    let wood = |count| Item::stack(ItemId::LightWood, count);
    let mut inventory = Inventory::default();
    assert!(inventory.add(wood(60)));
    assert!(inventory.add(wood(60)));
    assert_eq!(piles(&inventory), [STACK, 21]);
    assert_eq!(inventory.count(ItemId::LightWood), 120);
    // Another tier is another material.
    assert!(inventory.add(Item::new(ItemId::DarkWood)));
    assert_eq!(inventory.count(ItemId::LightWood), 120);

    assert!(!inventory.take(ItemId::LightWood, 121));
    assert_eq!(piles(&inventory), [STACK, 21]);
    assert!(inventory.take(ItemId::LightWood, 40));
    assert_eq!(piles(&inventory), [80]);

    // Without a free place there is room only on the pile.
    while inventory.add(Item::new(ItemId::PlateBoots)) {}
    assert!(!inventory.add(wood(20)));
    assert_eq!(piles(&inventory), [80]);
    assert!(inventory.add(wood(19)));
    assert_eq!(piles(&inventory), [STACK]);
}

#[test]
fn a_pile_dragged_on_another_joins_it() {
    let pile = |count, serial| {
        let mut pile = Item::stack(ItemId::LightWood, count);
        pile.serial = Some(serial);
        Some(pile)
    };
    let mut chest = Chest::default();
    chest.items[0] = pile(50, 1);
    let mut inventory = Inventory::empty();
    assert!(inventory.put(Place::Bag(3), pile(60, 2).unwrap()));

    // What is too much stays where it was. The number of each pile does too.
    assert!(inventory.swap(Place::Chest(0), Place::Bag(3), Some(&mut chest)));
    assert_eq!(inventory.get(Place::Bag(3), &chest), pile(STACK, 2));
    assert_eq!(chest.items[0], pile(11, 1));
    // On a full one nothing moves.
    assert!(inventory.swap(Place::Chest(0), Place::Bag(3), Some(&mut chest)));
    assert_eq!(chest.items[0], pile(11, 1));

    assert!(inventory.take(ItemId::LightWood, 20));
    assert!(inventory.swap(Place::Chest(0), Place::Bag(3), Some(&mut chest)));
    assert_eq!(inventory.get(Place::Bag(3), &chest), pile(90, 2));
    assert_eq!(chest.items[0], None);
}

#[test]
fn an_item_is_destroyed_only_where_its_owner_saw_it() {
    let mut game = Game::new();
    let player = game.player();
    game.resource_mut::<Chest>().items = open_chest().items;
    let before = game.get::<Inventory>(player);
    let bow = PlayerCommand::Discard {
        place: Place::Bag(0),
        item: ItemId::RunicLongbow,
    };
    let sword = PlayerCommand::Discard {
        place: WEAPON,
        item: ItemId::RunicSabre,
    };

    // Another item took its place, or it belongs to everybody.
    for (place, item) in [
        (Place::Bag(1), ItemId::RunicLongbow),
        (Place::Bag(9), ItemId::RunicLongbow),
        (Place::Chest(0), ItemId::RunicRod),
    ] {
        game.command(PlayerCommand::Discard { place, item });
    }
    game.steps(2);
    assert_eq!(game.get::<Inventory>(player), before);
    assert_eq!(game.resource::<Chest>().items, open_chest().items);

    // During a fight only the bag can be emptied.
    game.set(player, InCombat::default());
    game.steps(1);
    game.command(bow);
    game.command(sword);
    game.steps(2);
    let chest = Chest::default();
    assert_eq!(game.inventory(player).get(Place::Bag(0), &chest), None);
    assert_eq!(game.weapon(player), Some(ItemId::RunicSabre));

    game.app.world_mut().entity_mut(player).remove::<InCombat>();
    game.command(sword);
    game.steps(2);
    assert_eq!(game.weapon(player), None);
}

#[test]
fn swapping_pieces_does_not_reset_the_cooldown() {
    let mut game = Game::new();
    let player = game.player();
    game.cast(player, SpellId::RunicSpin, START + Vec2::X, None);
    game.seconds(0.4);
    let before = game.get::<Cooldowns>(player).remaining(SpellId::RunicSpin);
    assert!(before > 0.9);

    for _ in 0..2 {
        game.wield(player, 0);
    }
    assert_eq!(game.weapon(player), Some(ItemId::RunicSabre));
    let after = game.get::<Cooldowns>(player).remaining(SpellId::RunicSpin);
    assert!(after > 0.8 && after < before, "{before} {after}");
}

#[test]
fn a_spell_on_the_same_key_waits_for_the_one_before() {
    let mut game = Game::new();
    let player = game.player();
    let ready = |game: &Game, spell| game.get::<Cooldowns>(player).is_ready(spell);
    let left = |game: &Game, spell| game.get::<Cooldowns>(player).remaining(spell);
    game.cast(player, SpellId::VitalShield, START, None);
    game.steps(4);
    let before = left(&game, SpellId::VitalShield);
    assert!(before > 1.0);

    // Another spell of the same helmet, and back.
    let helmet = Place::Equipped(Slot::Helmet);
    for spell in [SpellId::Concentration, SpellId::VitalShield] {
        game.command(PlayerCommand::ChooseSpell {
            place: helmet,
            spell,
        });
        game.steps(2);
        assert_eq!(
            game.inventory(player).spell(SpellKey::R, false),
            Some(spell)
        );
        assert!(left(&game, spell) > before - 0.5 && !ready(&game, spell));
        assert!(game.get::<Cooldowns>(player).share_left(spell) <= 1.0);
    }
    // The other keys do not wait.
    assert!(ready(&game, SpellId::RunicSpin) && ready(&game, SpellId::Rush));

    // Another weapon waits too.
    game.cast(player, SpellId::RunicSpin, START + Vec2::X, None);
    game.seconds(0.4);
    assert!(!ready(&game, SpellId::RunicSpin));
    game.wield(player, 0);
    let bow = game.inventory(player).spell(SpellKey::Q, false).unwrap();
    assert!(!ready(&game, bow));
    game.seconds(2.3);
    assert!(ready(&game, bow) && ready(&game, SpellId::RunicSpin));
}

#[test]
fn every_spell_is_always_on_the_same_key() {
    for item in ItemId::ALL {
        let def = item.def();
        for (group, spells) in (0..).zip(def.spells) {
            for spell in *spells {
                let key = def.slot.map(|slot| (slot, group));
                assert_eq!(source_of(*spell), key, "{item:?} {spell:?}");
            }
        }
    }
}

#[test]
fn equipment_changes_health_damage_and_speed() {
    let mut game = Game::new();
    let player = game.player();
    let close = |a: f32, b: f32| assert!((a - b).abs() < 0.001, "{a} {b}");
    // Helmet, armour and shoes of the first tier.
    close(game.get::<Health>(player).max, 1500.0);
    close(game.get::<Sheet>(player).0.damage, 1.04);
    close(game.get::<Sheet>(player).0.speed, 4.2);

    let mut inventory = game.inventory(player);
    inventory.add(Item::new(ItemId::PlateArmor3));
    assert!(inventory.swap(Place::Bag(2), Place::Equipped(Slot::Armor), None));
    game.steps(2);
    close(game.get::<Health>(player).max, 1720.0);
    close(game.get::<Sheet>(player).0.damage, 1.08);
    assert_eq!(game.health(player), 1500.0, "a new piece does not heal");
}

#[test]
fn the_bag_has_every_slot_after_being_saved_and_read() {
    let mut inventory = Inventory::default();
    assert_eq!(BAG_SLOTS, 64);
    assert!(inventory.put(Place::Bag(BAG_SLOTS - 1), Item::new(ItemId::PlateBoots)));
    let bytes = postcard::to_extend(&inventory, Vec::new()).expect("it can be written");
    let read: Inventory = postcard::from_bytes(&bytes).expect("it can be read");
    assert_eq!(read, inventory);
    assert!(read.carried(Place::Bag(BAG_SLOTS - 1)).is_some());
}

/// Pieces of each item with its rarity, wherever its owner keeps it.
fn all_pieces(inventory: &Inventory) -> Vec<(ItemId, Rarity)> {
    let owned = inventory.items().map(|(_, item)| item);
    let mut pieces: Vec<_> = owned
        .flat_map(|item| std::iter::repeat_n((item.id, item.rarity), item.count.into()))
        .collect();
    pieces.sort_unstable_by_key(|(id, rarity)| (*id as u16, *rarity as u8));
    pieces
}

#[test]
fn tidying_joins_piles_and_keeps_every_piece() {
    let mut inventory = Inventory::empty();
    let mut fine = Item::new(ItemId::RunicSabre);
    fine.rarity = Rarity::Excellent;
    let items = [
        (60, Item::stack(ItemId::LightWood, 60)),
        (3, Item::new(ItemId::RunicSabre)),
        (9, Item::stack(ItemId::LightWood, 70)),
        (11, fine),
        (40, Item::new(ItemId::PlateBoots)),
    ];
    for (slot, item) in items {
        assert!(inventory.put(Place::Bag(slot), item));
    }
    let before = all_pieces(&inventory);
    inventory.tidy();
    assert_eq!(all_pieces(&inventory), before);
    let order: Vec<_> = (0..6)
        .map(|slot| inventory.carried(Place::Bag(slot)).map(|item| item.id))
        .collect();
    // Weapons, then armour, then materials: the two piles became full and rest.
    assert!(matches!(order[0], Some(ItemId::RunicSabre)));
    assert_eq!(order[2], Some(ItemId::PlateBoots));
    assert_eq!(piles(&inventory), [STACK, 130 - STACK]);
    assert_eq!(order[5], None);
    let tidied = inventory.clone();
    inventory.tidy();
    assert_eq!(inventory, tidied);
}

#[test]
fn splitting_and_moving_at_random_keeps_every_piece() {
    let mut inventory = Inventory::empty();
    assert!(inventory.put(Place::Bag(0), Item::stack(ItemId::LightWood, STACK)));
    assert!(inventory.put(Place::Bag(1), Item::stack(ItemId::Limestone, 7)));
    assert!(inventory.put(Place::Vault(0), Item::stack(ItemId::LightWood, 40)));
    let before = all_pieces(&inventory);
    let mut seed: u64 = 0x5EED;
    let mut random = move |below: usize| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        (seed >> 33) as usize % below
    };
    for step in 0..4000 {
        let mut place = || {
            let slot = random(8);
            if random(2) == 0 {
                Place::Bag(slot)
            } else {
                Place::Vault(slot)
            }
        };
        let (from, to) = (place(), place());
        match random(4) {
            0 => _ = inventory.swap(from, to, None),
            1 if step % 50 == 0 => inventory.tidy(),
            _ => _ = inventory.divide(from, random(110) as u8),
        }
        assert_eq!(all_pieces(&inventory), before, "step {step}");
        let empty = inventory
            .items()
            .any(|(_, item)| item.count == 0 || item.count > STACK);
        assert!(!empty, "step {step}");
    }
}

#[test]
fn a_pile_is_not_divided_without_a_free_slot_or_in_wrong_numbers() {
    let mut inventory = Inventory::empty();
    assert!(inventory.put(Place::Bag(0), Item::stack(ItemId::LightWood, 10)));
    let before = inventory.clone();
    for amount in [0, 10, 11, 255] {
        assert!(!inventory.divide(Place::Bag(0), amount), "{amount}");
    }
    assert_eq!(inventory, before);
    while inventory.add(Item::new(ItemId::PlateBoots)) {}
    let full = inventory.clone();
    assert!(!inventory.divide(Place::Bag(0), 3));
    assert_eq!(inventory, full);
}
