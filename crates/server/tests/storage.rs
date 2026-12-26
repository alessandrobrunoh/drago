//! Characters and items in a real database.

mod common;

use bevy::math::Vec2;
use common::Database;
use drago_rules::{
    combat::spells::SpellId,
    config::START_GOLD,
    gold::{Gold, GoldReason, Ledger},
    items::{
        catalog::{ItemId, Slot},
        chest::Chest,
        inventory::{Inventory, Item, Place, Signature},
        sack::Fallen,
    },
};
use drago_server::{
    people::Character,
    storage::{
        Changes, SavedSack, create_account, find_account, load, load_world, number_items, open,
        write,
    },
};
use sqlx::PgPool;
use uuid::Uuid;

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

/// Writes only this character.
async fn save(pool: &PgPool, character: &Character) -> Result<(), sqlx::Error> {
    write(pool, &character.clone().into()).await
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
fn a_save_cut_short_leaves_items_in_the_bag_or_in_the_vault() {
    with_database(|pool| async move {
        let id = create_account(&pool, "Anna", "impronta").await.unwrap();
        let mut before = load(&pool, id).await.unwrap();
        assert!(before.inventory.add(Item::stack(ItemId::LightWood, 90)));
        let pile = Place::Bag(2);
        assert!(before.inventory.swap(pile, Place::Vault(5), None));
        assert!(before.inventory.add(Item::stack(ItemId::LightWood, 5)));
        number_items(&mut before.inventory);
        save(&pool, &before).await.unwrap();
        assert_eq!(load(&pool, id).await.unwrap(), before);

        // A bow takes a slot, two weapons swap places, and a pile fills another.
        let mut after = before.clone();
        assert!(after.inventory.swap(Place::Bag(0), Place::Vault(47), None));
        assert!(after.inventory.swap(HAND, Place::Vault(47), None));
        assert!(after.inventory.deposit_materials());
        assert_eq!(after.inventory.vault_used(), 2);

        // The database stops the save at each of its three changes to the rows,
        // and then at the very end.
        for (name, moment) in [
            ("logged", "BEFORE INSERT ON item_log"),
            ("deleted", "AFTER DELETE ON items"),
            ("written", "AFTER INSERT OR UPDATE ON items"),
        ] {
            stop_saves(&pool, name, &format!("TRIGGER {name} {moment}")).await;
            assert!(save(&pool, &after).await.is_err(), "{name}");
            let is_log = name == "logged";
            let table = if is_log { "item_log" } else { "items" };
            run(&pool, format!("DROP TRIGGER {name} ON {table}")).await;
            assert_eq!(load(&pool, id).await.unwrap(), before, "{name}");
        }
        stop_saves(
            &pool,
            "ended",
            "CONSTRAINT TRIGGER ended AFTER INSERT OR UPDATE ON items
             DEFERRABLE INITIALLY DEFERRED",
        )
        .await;
        assert!(save(&pool, &after).await.is_err());
        run(&pool, "DROP TRIGGER ended ON items".to_owned()).await;
        assert_eq!(load(&pool, id).await.unwrap(), before);

        save(&pool, &after).await.unwrap();
        assert_eq!(load(&pool, id).await.unwrap(), after);
    });
}

async fn run(pool: &PgPool, change: String) {
    sqlx::raw_sql(sqlx::AssertSqlSafe(change))
        .execute(pool)
        .await
        .unwrap();
}

/// From now on the database refuses to go on at some point of a save.
async fn stop_saves(pool: &PgPool, name: &str, trigger: &str) {
    run(
        pool,
        format!(
            "CREATE FUNCTION {name}() RETURNS trigger LANGUAGE plpgsql
                 AS $$ BEGIN RAISE EXCEPTION 'stopped'; END $$;
             CREATE {trigger} FOR EACH ROW EXECUTE FUNCTION {name}();"
        ),
    )
    .await;
}

/// Every number of an item, wherever it is.
async fn serials(pool: &PgPool) -> Vec<Uuid> {
    sqlx::query_scalar("SELECT id FROM items ORDER BY id")
        .fetch_all(pool)
        .await
        .unwrap()
}

/// What people and sacks hold must be what is new less what is gone.
async fn check_gold(pool: &PgPool) {
    let held = "SELECT ((SELECT coalesce(sum(gold), 0) FROM characters)
                      + (SELECT coalesce(sum(gold), 0) FROM sacks))::bigint";
    let ledger = load_world(pool).await.unwrap().ledger;
    let sum = |is_new: bool| -> u64 {
        GoldReason::ALL
            .into_iter()
            .filter(|reason| reason.is_new() == is_new)
            .map(|reason| ledger.total(reason))
            .sum()
    };
    assert_eq!(count(pool, held).await as u64, sum(true) - sum(false));
}

/// The database stops this save at each write, and at the very end. Each time
/// everything must be as before, and then the save goes through.
async fn cut_short(pool: &PgPool, changes: &Changes) {
    let before = snapshot(pool).await;
    for (name, table, moment) in [
        ("sack_written", "sacks", "BEFORE INSERT OR UPDATE"),
        ("person_written", "characters", "AFTER UPDATE"),
        ("item_logged", "item_log", "AFTER INSERT"),
        ("item_deleted", "items", "AFTER DELETE"),
        ("item_written", "items", "AFTER INSERT OR UPDATE"),
        ("sack_deleted", "sacks", "AFTER DELETE"),
        ("total_written", "gold_totals", "AFTER INSERT OR UPDATE"),
    ] {
        stop_saves(pool, name, &format!("TRIGGER {name} {moment} ON {table}")).await;
        let result = write(pool, changes).await;
        run(pool, format!("DROP TRIGGER {name} ON {table}")).await;
        assert!(result.is_err(), "{name} never happened");
        assert_eq!(snapshot(pool).await, before, "{name}");
        check_gold(pool).await;
    }
    stop_saves(
        pool,
        "all_written",
        "CONSTRAINT TRIGGER all_written AFTER UPDATE ON characters
         DEFERRABLE INITIALLY DEFERRED",
    )
    .await;
    assert!(write(pool, changes).await.is_err());
    run(pool, "DROP TRIGGER all_written ON characters".to_owned()).await;
    assert_eq!(snapshot(pool).await, before, "at the end");
    write(pool, changes).await.unwrap();
    check_gold(pool).await;
}

/// Everything that can be owned, as text.
async fn snapshot(pool: &PgPool) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT items::text FROM items
         UNION ALL SELECT concat(id, gold) FROM characters
         UNION ALL SELECT concat(id, gold) FROM sacks
         UNION ALL SELECT concat(reason, amount) FROM gold_totals
         ORDER BY 1",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

fn sack(gold: u64, mut items: Vec<Item>) -> SavedSack {
    for item in &mut items {
        item.serial.get_or_insert_with(|| Uuid::new_v4().as_u128());
    }
    SavedSack {
        id: Uuid::new_v4(),
        left: 90.0,
        fallen: Fallen {
            name: "Luca".to_owned(),
            position: Vec2::new(10.5, 20.5),
            gold,
            items,
        },
    }
}

fn ledger(enemies: u64, expired: u64) -> Option<Ledger> {
    let mut ledger = Ledger::default();
    ledger.count(GoldReason::Enemies, enemies);
    ledger.count(GoldReason::Expired, expired);
    Some(ledger)
}

#[test]
fn an_exchange_cut_in_half_never_happened() {
    with_database(|pool| async move {
        let anna = create_account(&pool, "Anna", "impronta").await.unwrap();
        let bruno = create_account(&pool, "Bruno", "impronta").await.unwrap();
        let mut anna = load(&pool, anna).await.unwrap();
        let mut bruno = load(&pool, bruno).await.unwrap();
        assert_eq!(anna.gold, Gold(START_GOLD));
        check_gold(&pool).await;

        // Two sacks: one is emptied, the other one keeps something.
        let wood = Item::stack(ItemId::LightWood, 40);
        let emptied = sack(30, vec![Item::new(ItemId::PlateHelmet), wood]);
        let mut halved = sack(
            50,
            vec![Item::new(ItemId::PlateArmor), Item::new(ItemId::PlateBoots)],
        );
        let first = Changes {
            sacks: vec![emptied.clone(), halved.clone()],
            ledger: ledger(80, 0),
            ..Changes::default()
        };
        write(&pool, &first).await.unwrap();
        check_gold(&pool).await;
        let all = serials(&pool).await;

        // In the same step: Anna and Bruno share a sack, Anna drops her sword in
        // a new one, a pile goes over another, and somebody leaves new Gold.
        anna.gold.add(30);
        assert!(anna.inventory.add(emptied.fallen.items[0]));
        assert!(bruno.inventory.add(emptied.fallen.items[1]));
        bruno.gold.add(20);
        halved.fallen.gold = 30;
        assert!(bruno.inventory.add(halved.fallen.items.remove(0)));
        let sword = anna.inventory.items().find(|(place, _)| *place == HAND);
        let (_, sword) = sword.expect("a sword in the hand");
        let bow = anna.inventory.items().find(|(_, it)| it.id == ItemId::Bow);
        let (bow_at, bow) = bow.expect("a bow in the bag");
        assert!(anna.inventory.discard(HAND, sword.id));
        assert!(anna.inventory.discard(bow_at, bow.id));
        // The bow is lost for good, the sword is on the ground.
        let dropped = sack(5, vec![sword]);
        let changes = Changes {
            characters: vec![anna.clone(), bruno.clone()],
            sacks: vec![halved.clone(), dropped.clone()],
            gone: vec![emptied.id],
            ledger: ledger(85, 0),
            ..Changes::default()
        };
        cut_short(&pool, &changes).await;

        for person in [&anna, &bruno] {
            assert_eq!(&load(&pool, person.id).await.unwrap(), person);
        }
        let mut saved = load_world(&pool).await.unwrap().sacks;
        let mut expected = vec![halved, dropped];
        saved.sort_by_key(|sack| sack.id);
        expected.sort_by_key(|sack| sack.id);
        assert_eq!(saved, expected);
        // Every item is still there, once: only the bow is gone.
        let bow = Uuid::from_u128(bow.serial.unwrap());
        let left: Vec<Uuid> = all.into_iter().filter(|id| *id != bow).collect();
        assert_eq!(serials(&pool).await, left);
        // Writing the same moment again changes nothing.
        let now = snapshot(&pool).await;
        write(&pool, &changes).await.unwrap();
        assert_eq!(snapshot(&pool).await, now);
    });
}

#[test]
fn a_sack_keeps_its_time_and_goes_with_what_is_inside() {
    with_database(|pool| async move {
        let mut old = sack(12, vec![Item::new(ItemId::PlateHelmet)]);
        let first = Changes {
            sacks: vec![old.clone()],
            ledger: ledger(12, 0),
            ..Changes::default()
        };
        write(&pool, &first).await.unwrap();
        let clocks = Changes {
            clocks: vec![(old.id, 41.5), (Uuid::new_v4(), 3.0)],
            ..Changes::default()
        };
        write(&pool, &clocks).await.unwrap();
        old.left = 41.5;
        assert_eq!(load_world(&pool).await.unwrap().sacks, [old.clone()]);

        let expired = Changes {
            gone: vec![old.id],
            ledger: ledger(12, 12),
            ..Changes::default()
        };
        write(&pool, &expired).await.unwrap();
        assert!(load_world(&pool).await.unwrap().sacks.is_empty());
        assert_eq!(count(&pool, "SELECT count(*) FROM items").await, 0);
        check_gold(&pool).await;
    });
}

#[test]
fn an_item_is_never_in_two_places() {
    with_database(|pool| async move {
        create_account(&pool, "Anna", "impronta").await.unwrap();
        for change in [
            // In the bag and in the vault at once.
            "UPDATE items SET vault = 0, vault_city = 'start' WHERE kind = 'bow'",
            // Nowhere.
            "UPDATE items SET bag = NULL WHERE kind = 'bow'",
            // In a vault of no city, and out of the vault.
            "UPDATE items SET bag = NULL, vault = 0 WHERE kind = 'bow'",
            "UPDATE items SET bag = NULL, vault = 48, vault_city = 'start' WHERE kind = 'bow'",
            // Two items in the same slot.
            "UPDATE items SET bag = NULL, vault = 0, vault_city = 'start' WHERE bag IS NOT NULL",
            // Of nobody, and in a sack that is not there.
            "UPDATE items SET owner = NULL WHERE kind = 'bow'",
            "UPDATE items SET owner = NULL, bag = NULL, sack = gen_random_uuid()
             WHERE kind = 'bow'",
        ] {
            let result = sqlx::query(change).execute(&pool).await;
            assert!(result.is_err(), "{change}");
        }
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

fn signed(id: ItemId, name: &str) -> Item {
    let mut item = Item::new(id);
    item.created_by = Signature::new(name);
    item
}

#[test]
fn piles_and_signatures_are_kept_from_owner_to_owner() {
    with_database(|pool| async move {
        let anna = create_account(&pool, "Anna", "impronta").await.unwrap();
        let bruno = create_account(&pool, "Bruno", "impronta").await.unwrap();
        let mut anna = load(&pool, anna).await.unwrap();
        let mut bruno = load(&pool, bruno).await.unwrap();
        // An empty signature is not a missing one: the weapons at the start have none.
        for item in [
            signed(ItemId::Axe, "Anna"),
            signed(ItemId::PlateHelmet, ""),
            Item::stack(ItemId::LightWood, 40),
        ] {
            assert!(anna.inventory.add(item));
        }
        assert!(number_items(&mut anna.inventory));
        save(&pool, &anna).await.unwrap();
        assert_eq!(load(&pool, anna.id).await.unwrap(), anna);

        // A pile that grows is still the same pile.
        const LOGGED: &str = "SELECT count(*) FROM item_log";
        let logged = count(&pool, LOGGED).await;
        assert!(anna.inventory.add(Item::stack(ItemId::LightWood, 5)));
        assert!(!number_items(&mut anna.inventory));
        save(&pool, &anna).await.unwrap();
        assert_eq!(load(&pool, anna.id).await.unwrap(), anna);
        assert_eq!(count(&pool, LOGGED).await, logged);

        let mut chest = Chest::default();
        for index in 2..5 {
            let (from, inside, to) = (Place::Bag(index), Place::Chest(0), Place::Bag(index + 5));
            assert!(anna.inventory.swap(from, inside, Some(&mut chest)));
            assert!(bruno.inventory.swap(inside, to, Some(&mut chest)));
        }
        for character in [&anna, &bruno] {
            save(&pool, character).await.unwrap();
            assert_eq!(&load(&pool, character.id).await.unwrap(), character);
        }

        // Nobody can sign what another person crafted.
        for item in bruno.inventory.items_mut() {
            item.created_by = Signature::new("Bruno");
        }
        save(&pool, &bruno).await.unwrap();
        let saved = load(&pool, bruno.id).await.unwrap().inventory;
        let axe = saved.items().find(|(_, item)| item.id == ItemId::Axe);
        let (_, axe) = axe.expect("the axe is there");
        assert_eq!(axe.created_by, Signature::new("Anna"));
    });
}

#[test]
fn what_was_saved_before_the_piles_is_one_of_each() {
    with_database(|pool| async move {
        let id = create_account(&pool, "Anna", "impronta").await.unwrap();
        let before = load(&pool, id).await.unwrap();
        sqlx::raw_sql("ALTER TABLE items DROP COLUMN quantity, DROP COLUMN created_by")
            .execute(&pool)
            .await
            .unwrap();
        sqlx::raw_sql(include_str!("../migrations/0004_crafted_items.sql"))
            .execute(&pool)
            .await
            .unwrap();
        assert_eq!(load(&pool, id).await.unwrap(), before);
    });
}

#[test]
fn an_impossible_pile_or_signature_stops_the_login() {
    with_database(|pool| async move {
        let id = create_account(&pool, "Anna", "impronta").await.unwrap();
        for (change, back) in [
            // Bows do not stack.
            (
                "UPDATE items SET quantity = 2 WHERE kind = 'bow'",
                "UPDATE items SET quantity = 1",
            ),
            (
                "UPDATE items SET created_by = 'due parole' WHERE kind = 'bow'",
                "UPDATE items SET created_by = NULL",
            ),
        ] {
            sqlx::query(change).execute(&pool).await.unwrap();
            assert!(load(&pool, id).await.is_err(), "{change}");
            sqlx::query(back).execute(&pool).await.unwrap();
            assert!(load(&pool, id).await.is_ok(), "{back}");
        }
        // The table refuses the others on its own.
        for change in [
            "UPDATE items SET quantity = 0",
            "UPDATE items SET quantity = 100",
        ] {
            assert!(sqlx::query(change).execute(&pool).await.is_err());
        }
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
