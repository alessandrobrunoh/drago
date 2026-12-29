//! Rarity, durability and what they cost.

use drago_rules::{
    gold::{Gold, Ledger},
    items::{
        catalog::{ItemId, Rune, Slot},
        inventory::{Inventory, Item, Place},
        rarity::Rarity,
        repair::repair,
        repair_quote::RepairQuote,
        rune_replacement::replace_rune,
        service_refusal::ServiceRefusal,
    },
};

const HAND: Place = Place::Equipped(Slot::Weapon);

fn with(id: ItemId, rarity: Rarity) -> Item {
    let mut item = Item::new(id);
    item.rarity = rarity;
    item
}

#[test]
fn a_masterpiece_stays_below_the_next_tier() {
    let damage = |item: Item| item.attack().unwrap().damage;
    assert!((damage(with(ItemId::RunicSabre, Rarity::Good)) - 40.6).abs() < 0.001);
    assert!((damage(with(ItemId::RunicSabre, Rarity::Masterpiece)) - 46.6).abs() < 0.001);
    assert!((damage(with(ItemId::RunicSabre3, Rarity::Masterpiece)) - 66.5).abs() < 0.001);
    let jacket = with(ItemId::LeatherJacket, Rarity::Outstanding);
    assert!((jacket.stats().health - 118.0).abs() < 0.001);
}

#[test]
fn a_draw_follows_the_chances() {
    assert_eq!(Rarity::draw(0.0), Rarity::Normal);
    assert_eq!(Rarity::draw(0.61), Rarity::Good);
    assert_eq!(Rarity::draw(0.995), Rarity::Masterpiece);
}

#[test]
fn the_rune_breaks_for_good_and_a_spent_weapon_does_nothing() {
    let mut weapon = Item::new(ItemId::RunicSabre);
    weapon.rune = Some(Rune::Fire);
    weapon.wear(8_501);
    assert!(weapon.rune_broken);
    assert_eq!(weapon.active_rune(), None);
    assert!(weapon.attack().is_some());
    weapon.wear(10_000);
    assert_eq!(weapon.durability, 100);
    assert!(weapon.attack().is_none());
}

#[test]
fn a_repair_costs_the_missing_part_and_a_fee() {
    let mut sword = Item::new(ItemId::RunicSabre2);
    sword.durability = 5_000;
    let quote = RepairQuote::of(&sword, 10).unwrap();
    assert_eq!((quote.price, quote.fee, quote.total()), (102, 11, 113));

    let mut inventory = Inventory::empty();
    assert!(inventory.put(HAND, sword));
    let (mut gold, mut ledger) = (Gold(113), Ledger::default());
    assert_eq!(
        repair(&mut inventory, &mut gold, HAND, 10, &mut ledger),
        Ok(())
    );
    assert_eq!(
        (gold.0, inventory.weapon_item().unwrap().durability),
        (0, 10_000)
    );
}

#[test]
fn a_worn_weapon_takes_no_new_rune() {
    let mut weapon = Item::new(ItemId::RunicSabre);
    weapon.rune = Some(Rune::Fire);
    weapon.durability = 1_499;
    let mut inventory = Inventory::empty();
    assert!(inventory.put(HAND, weapon));
    assert!(inventory.add(Item::new(Rune::Holy.item())));
    let (mut gold, mut ledger) = (Gold(1_000), Ledger::default());
    let refused = replace_rune(&mut inventory, &mut gold, HAND, Place::Bag(0), &mut ledger);
    assert_eq!(refused, Err(ServiceRefusal::TooWorn));
    assert_eq!(gold.0, 1_000);
}
