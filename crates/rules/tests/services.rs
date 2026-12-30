//! Who sells runes, who changes them and who repairs, asked through commands.

mod common;

use bevy::prelude::*;
use common::{Game, START};
use drago_rules::{
    actors::player::PlayerCommand,
    combat::fight::InCombat,
    gold::Gold,
    items::{
        catalog::{ItemId, NpcId, NpcService, Rune, Slot},
        crafting::{AtCrafter, craft},
        inventory::{Inventory, Item, Place},
        rune_replacement::replace_rune,
        service_refusal::ServiceRefusal,
    },
    world::{city::City, grid::tile_center, grid::tile_of},
};

const HAND: Place = Place::Equipped(Slot::Weapon);

/// Where somebody of the city stands, as `Map::open_with_city` puts them.
fn place_of(npc: NpcId) -> Vec2 {
    let city = City { center: START };
    city.place_of(npc).expect("lives in the city")
}

/// A player with an empty bag, at the window of somebody.
fn customer_of(npc: NpcId) -> (Game, Entity) {
    let mut game = Game::with_city();
    let player = game.player();
    *game.inventory(player) = Inventory::empty();
    game.place(player, place_of(npc) + Vec2::X);
    game.set(player, AtCrafter(npc));
    (game, player)
}

fn gold(game: &Game, player: Entity) -> u64 {
    game.get::<Gold>(player).0
}

fn weapon(game: &Game, player: Entity) -> Item {
    let inventory = game.get::<Inventory>(player);
    *inventory.weapon_item().expect("a weapon in hand")
}

#[test]
fn the_three_of_runes_stand_close_and_craft_nothing() {
    for npc in [NpcId::RuneMerchant, NpcId::RuneKeeper, NpcId::Repairer] {
        assert!(!npc.def().is_crafter(), "{npc:?}");
        assert!(ItemId::made_by(npc).next().is_none(), "{npc:?}");
        assert!(
            craft(
                &Inventory::empty(),
                Gold(1_000),
                ItemId::RunicSabre,
                npc,
                None
            )
            .is_err()
        );
    }
    assert_eq!(
        NpcId::Repairer.def().service,
        Some(NpcService::Repairs { fee: 10 })
    );
    let tiles =
        [NpcId::RuneMerchant, NpcId::RuneKeeper, NpcId::Repairer].map(|npc| tile_of(place_of(npc)));
    for pair in tiles.windows(2) {
        assert!(tile_center(pair[0]).distance(tile_center(pair[1])) < 4.0);
    }
}

#[test]
fn a_rune_is_bought_only_next_to_who_sells_it() {
    let (mut game, player) = customer_of(NpcId::RuneMerchant);
    game.command(PlayerCommand::BuyRune(Rune::Holy));
    game.steps(3);
    assert_eq!(gold(&game, player), 700);
    assert_eq!(game.get::<Inventory>(player).count(Rune::Holy.item()), 1);

    game.set(player, AtCrafter(NpcId::Repairer));
    game.command(PlayerCommand::BuyRune(Rune::Holy));
    game.steps(3);
    assert_eq!(gold(&game, player), 700, "somebody else sells nothing");

    game.place(player, START);
    game.set(player, AtCrafter(NpcId::RuneMerchant));
    game.command(PlayerCommand::BuyRune(Rune::Fire));
    game.steps(3);
    assert_eq!(gold(&game, player), 700, "too far");
}

#[test]
fn nothing_is_served_during_a_fight() {
    let (mut game, player) = customer_of(NpcId::RuneMerchant);
    game.set(player, InCombat::default());
    game.command(PlayerCommand::BuyRune(Rune::Fire));
    game.steps(3);
    assert_eq!(gold(&game, player), 1_000);
}

#[test]
fn a_new_rune_is_paid_once_and_destroys_the_old_one() {
    let (mut game, player) = customer_of(NpcId::RuneKeeper);
    let mut rod = Item::new(ItemId::RunicRod2);
    rod.rune = Some(Rune::Fire);
    assert!(game.inventory(player).put(HAND, rod));
    assert!(game.inventory(player).add(Item::new(Rune::Stone.item())));
    assert!(game.inventory(player).add(Item::new(Rune::Stone.item())));
    let change = PlayerCommand::ReplaceRune {
        weapon: HAND,
        rune: Place::Bag(0),
    };
    // Sent twice by mistake.
    game.command(change);
    game.command(change);
    game.steps(3);
    assert_eq!(weapon(&game, player).rune, Some(Rune::Stone));
    assert_eq!(gold(&game, player), 700);
    let inventory = game.get::<Inventory>(player);
    assert_eq!(inventory.count(Rune::Stone.item()), 1);
    assert_eq!(inventory.count(Rune::Fire.item()), 0);
}

#[test]
fn a_broken_rune_can_be_changed_for_the_same_one() {
    let mut rod = Item::new(ItemId::RunicRod);
    rod.rune = Some(Rune::Holy);
    let mut inventory = Inventory::empty();
    assert!(inventory.put(HAND, rod));
    assert!(inventory.add(Item::new(Rune::Holy.item())));
    let (mut gold, mut ledger) = (Gold(1_000), default());
    assert_eq!(
        replace_rune(&mut inventory, &mut gold, HAND, Place::Bag(0), &mut ledger),
        Err(ServiceRefusal::SameRune)
    );
    let mut broken = *inventory.weapon_item().unwrap();
    broken.rune_broken = true;
    let mut inventory = Inventory::empty();
    assert!(inventory.put(HAND, broken));
    assert!(inventory.add(Item::new(Rune::Holy.item())));
    assert_eq!(
        replace_rune(&mut inventory, &mut gold, HAND, Place::Bag(0), &mut ledger),
        Ok(())
    );
    assert!(!inventory.weapon_item().unwrap().rune_broken);
    assert_eq!(gold.0, 850);
}

#[test]
fn a_repair_costs_the_fee_and_leaves_the_rune_broken() {
    let (mut game, player) = customer_of(NpcId::Repairer);
    let mut sword = Item::new(ItemId::RunicSabre2);
    sword.durability = 5_000;
    sword.rune = Some(Rune::Fire);
    sword.rune_broken = true;
    assert!(game.inventory(player).put(HAND, sword));
    game.command(PlayerCommand::Repair {
        place: HAND,
        item: ItemId::RunicSabre,
    });
    game.steps(3);
    assert_eq!(gold(&game, player), 1_000, "another item is there");

    game.command(PlayerCommand::Repair {
        place: HAND,
        item: ItemId::RunicSabre2,
    });
    game.steps(3);
    assert_eq!(gold(&game, player), 1_000 - 113);
    let repaired = weapon(&game, player);
    assert_eq!(repaired.durability, 10_000);
    assert!(repaired.rune_broken);
}
