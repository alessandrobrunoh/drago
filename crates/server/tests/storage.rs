//! Characters and items in a real database.

mod common;

use bevy::math::Vec2;
use common::Database;
use drago_rules::{
    combat::spells::SpellId,
    items::{
        catalog::{ItemId, Slot},
        chest::Chest,
        inventory::{Inventory, Item, Place},
    },
};
use drago_server::storage::{create_account, find_account, load, number_items, open, save};
use sqlx::PgPool;

const HAND: Place = Place::Equipped(Slot::Weapon);
const HELMET: Place = Place::Equipped(Slot::Helmet);

/// Chosen spells of the item in a place.
fn spells(inventory: &Inventory, place: Place) -> Vec<SpellId> {
    let (_, item) = inventory
        .items()
        .find(|(other, _)| *other == place)
        .expect("an item is there");
    item.spells().collect()
}

fn with_database<F: Future<Output = ()>>(test: impl FnOnce(PgPool) -> F) {
    let database = Database::new();
    let runtime = tokio::runtime::Runtime::new().unwrap();
    runtime.block_on(async {
        let pool = open(&database.url()).await.unwrap();
        test(pool.clone()).await;
        pool.close().await;
    });
}

async fn count(pool: &PgPool, question: &'static str) -> i64 {
    sqlx::query_scalar(question).fetch_one(pool).await.unwrap()
}

#[test]
fn a_new_character_has_the_starting_equipment() {
    with_database(|pool| async move {
        let id = create_account(&pool, "Anna", "impronta").await.unwrap();
        let anna = load(&pool, id).await.unwrap();
        assert_eq!((anna.id, anna.name.as_str()), (id, "Anna"));
        assert_eq!((anna.position, anna.health), (None, None));
        let kinds = |inventory: &Inventory| -> Vec<_> {
            inventory
                .items()
                .map(|(place, item)| (place, item.id))
                .collect()
        };
        assert_eq!(kinds(&anna.inventory), kinds(&Inventory::default()));

        // The same person, however the name is written.
        let found = find_account(&pool, "ANNA").await.unwrap();
        assert_eq!(found, Some((id, "impronta".to_owned())));
        assert_eq!(find_account(&pool, "Bruno").await.unwrap(), None);
        let again = create_account(&pool, "anna", "altra").await.unwrap_err();
        assert!(again.into_database_error().unwrap().is_unique_violation());
    });
}

#[test]
fn what_is_saved_is_what_is_read() {
    with_database(|pool| async move {
        let id = create_account(&pool, "Anna", "impronta").await.unwrap();
        let mut anna = load(&pool, id).await.unwrap();
        anna.position = Some(Vec2::new(123.25, 456.5));
        anna.health = Some(321.0);
        // Two weapons swap places, and some items change spells.
        assert!(anna.inventory.swap(Place::Bag(0), HAND, None));
        let sword = Place::Bag(0);
        for (place, spell) in [
            (HELMET, SpellId::Purify),
            (sword, SpellId::Slash),
            (sword, SpellId::Whirlwind),
        ] {
            anna.inventory.choose_spell(place, spell);
            assert!(spells(&anna.inventory, place).contains(&spell));
        }
        anna.inventory.add(Item::new(ItemId::PlateArmor));
        assert!(number_items(&mut anna.inventory));
        assert!(!number_items(&mut anna.inventory));
        for _ in 0..2 {
            save(&pool, &anna).await.unwrap();
            assert_eq!(load(&pool, id).await.unwrap(), anna);
        }
        // Seven at the beginning and one found later, each written down once.
        assert_eq!(count(&pool, "SELECT count(*) FROM item_log").await, 8);
    });
}

#[test]
fn old_choices_become_names_of_spells() {
    with_database(|pool| async move {
        let id = create_account(&pool, "Anna", "impronta").await.unwrap();
        // The table as it was, with the second spell chosen everywhere.
        sqlx::raw_sql(
            "ALTER TABLE items DROP COLUMN spells;
             ALTER TABLE items ADD COLUMN choice smallint NOT NULL DEFAULT 1;",
        )
        .execute(&pool)
        .await
        .unwrap();
        sqlx::raw_sql(include_str!("../migrations/0003_item_spells.sql"))
            .execute(&pool)
            .await
            .unwrap();
        let anna = load(&pool, id).await.unwrap().inventory;
        assert_eq!(spells(&anna, HELMET), [SpellId::WarCry]);
        assert_eq!(
            spells(&anna, Place::Equipped(Slot::Shoes)),
            [SpellId::FrostField]
        );
        // The jacket no longer has the spell that was chosen.
        let armor = Place::Equipped(Slot::Armor);
        assert_eq!(
            spells(&anna, armor),
            spells(&Inventory::default(), armor),
            "the first of the group"
        );
        assert_eq!(spells(&anna, HAND), spells(&Inventory::default(), HAND));
    });
}

#[test]
fn a_spell_that_is_gone_leaves_the_first_of_its_group() {
    with_database(|pool| async move {
        let id = create_account(&pool, "Anna", "impronta").await.unwrap();
        sqlx::query("UPDATE items SET spells = '{laser,whirlwind}' WHERE kind = 'sword'")
            .execute(&pool)
            .await
            .unwrap();
        let anna = load(&pool, id).await.unwrap().inventory;
        let mut expected = spells(&Inventory::default(), HAND);
        expected[1] = SpellId::Whirlwind;
        assert_eq!(spells(&anna, HAND), expected);
    });
}

#[test]
fn an_item_never_has_two_owners() {
    with_database(|pool| async move {
        for is_giver_first in [true, false] {
            let names = if is_giver_first {
                ["Anna", "Bruno"]
            } else {
                ["Carla", "Dario"]
            };
            let giver = create_account(&pool, names[0], "impronta").await.unwrap();
            let taker = create_account(&pool, names[1], "impronta").await.unwrap();
            let mut giver = load(&pool, giver).await.unwrap();
            let mut taker = load(&pool, taker).await.unwrap();
            let mut chest = Chest::default();
            let inside = Place::Chest(0);
            assert!(giver.inventory.swap(HAND, inside, Some(&mut chest)));
            assert!(
                taker
                    .inventory
                    .swap(inside, Place::Bag(9), Some(&mut chest))
            );

            // Whatever the order of the saves, the result is the same.
            let mut both = [&giver, &taker];
            if !is_giver_first {
                both.reverse();
            }
            for character in both {
                save(&pool, character).await.unwrap();
            }
            assert_eq!(load(&pool, giver.id).await.unwrap(), giver);
            assert_eq!(load(&pool, taker.id).await.unwrap(), taker);
        }
        assert_eq!(count(&pool, "SELECT count(*) FROM items").await, 28);
    });
}

#[test]
fn an_unknown_item_stops_the_login_instead_of_disappearing() {
    with_database(|pool| async move {
        let id = create_account(&pool, "Anna", "impronta").await.unwrap();
        sqlx::query("UPDATE items SET kind = 'laser' WHERE kind = 'bow'")
            .execute(&pool)
            .await
            .unwrap();
        assert!(load(&pool, id).await.is_err());
        assert_eq!(count(&pool, "SELECT count(*) FROM items").await, 7);
    });
}
