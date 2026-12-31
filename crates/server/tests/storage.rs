//! Characters and items in a real database.

mod common;

use bevy::math::Vec2;
use common::Database;
use drago_rules::{
    combat::spells::{SpellId, StatusId},
    config::START_GOLD,
    fame::Fame,
    gold::{Gold, GoldReason, Ledger},
    guilds::{Guild, GuildId, GuildMember, Guilds, LogEvent, RoleId},
    items::{
        catalog::{ItemId, MarketId, Rune, Slot},
        chest::Chest,
        inventory::{Inventory, Item, Place, Signature},
        rarity::Rarity,
        sack::Fallen,
        tabs::{Tab, TabId, TabLook, TabOwner},
    },
    market::{
        fees::Rate,
        now,
        trade::{Customer, Exchange, Goods, Receipt, Refusal},
    },
    siege::{SavedTerritory, Side, SideId, SideRank, Sides, Territory},
    world::territory::SLOTS,
};
use drago_server::{
    people::Character,
    storage::{
        Changes, SavedSack, SavedTab, create_account, find_account, load, load_world, number_items,
        open, write,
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
        assert_eq!((anna.fame, anna.lasting.len()), (Fame(0), 0));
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
            (sword, SpellId::RunicThrust),
            (sword, SpellId::RunicWave),
        ] {
            anna.inventory.choose_spell(place, spell);
            assert!(spells(&anna.inventory, place).contains(&spell));
        }
        anna.inventory.add(Item::new(ItemId::PlateArmor));
        assert!(number_items(&mut anna.inventory));
        assert!(!number_items(&mut anna.inventory));
        anna.fame = Fame(1_300_000_000_000);
        anna.lasting = vec![(StatusId::Renowned, 1234.5)];
        for _ in 0..2 {
            save(&pool, &anna).await.unwrap();
            assert_eq!(load(&pool, id).await.unwrap(), anna);
        }
        // Seven at the beginning and one found later, each written down once.
        assert_eq!(count(&pool, "SELECT count(*) FROM item_log").await, 8);
    });
}

#[test]
fn what_is_in_the_slots_of_potion_and_food_is_read_as_it_was() {
    with_database(|pool| async move {
        let id = create_account(&pool, "Anna", "impronta").await.unwrap();
        let mut anna = load(&pool, id).await.unwrap();
        for (slot, item, count) in [
            (Slot::Potion, ItemId::HealingPotion, 10),
            (Slot::Food, ItemId::HunterStew, 3),
        ] {
            let pile = Item::stack(item, count);
            assert!(anna.inventory.put(Place::Equipped(slot), pile));
        }
        number_items(&mut anna.inventory);
        anna.lasting = vec![(StatusId::StewFed, 600.0)];
        save(&pool, &anna).await.unwrap();
        assert_eq!(load(&pool, id).await.unwrap(), anna);
    });
}

#[test]
fn who_was_here_before_the_fame_starts_from_nothing_and_loses_nothing() {
    with_database(|pool| async move {
        let mut anna = person(&pool, "Anna").await;
        anna.gold = Gold(4321);
        assert!(anna.inventory.add(Item::stack(ItemId::LightWood, 12)));
        number_items(&mut anna.inventory);
        anna.fame = Fame(77);
        anna.lasting = vec![(StatusId::Renowned, 60.0)];
        save(&pool, &anna).await.unwrap();
        // The tables as they were.
        let old = "ALTER TABLE characters DROP COLUMN fame; DROP TABLE character_statuses;";
        for change in [old, include_str!("../migrations/0008_fame.sql")] {
            sqlx::raw_sql(change).execute(&pool).await.unwrap();
        }
        anna.fame = Fame(0);
        anna.lasting.clear();
        assert_eq!(load(&pool, anna.id).await.unwrap(), anna);
    });
}

#[test]
fn a_buff_ends_in_the_save_too_and_an_unknown_one_stops_nobody() {
    with_database(|pool| async move {
        let mut anna = person(&pool, "Anna").await;
        let mut bruno = person(&pool, "Bruno").await;
        for person in [&mut anna, &mut bruno] {
            person.lasting = vec![(StatusId::Renowned, 60.0)];
            save(&pool, person).await.unwrap();
        }
        anna.lasting.clear();
        save(&pool, &anna).await.unwrap();
        assert_eq!(load(&pool, anna.id).await.unwrap().lasting, []);
        assert_eq!(load(&pool, bruno.id).await.unwrap(), bruno);

        let gone = "UPDATE character_statuses SET kind = 'gone'";
        run(&pool, gone.to_owned()).await;
        assert_eq!(
            count(&pool, "SELECT count(*) FROM character_statuses").await,
            1
        );
        bruno.lasting.clear();
        assert_eq!(load(&pool, bruno.id).await.unwrap(), bruno);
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
            "CREATE OR REPLACE FUNCTION {name}() RETURNS trigger LANGUAGE plpgsql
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

/// What people, sacks and markets hold must be what is new less what is gone.
async fn check_gold(pool: &PgPool) {
    let held = "SELECT ((SELECT coalesce(sum(gold), 0) FROM characters)
                      + (SELECT coalesce(sum(gold), 0) FROM sacks)
                      + (SELECT coalesce(sum(locked_gold), 0) FROM market_orders))::bigint";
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

/// Name, table and moment of a write.
type Moment = (&'static str, &'static str, &'static str);

/// The database stops this save at each of these writes, and at the very end.
/// Each time everything must be as before, and then the save goes through.
async fn cut_short(pool: &PgPool, changes: &Changes, moments: &[Moment]) {
    let before = snapshot(pool).await;
    for (name, table, moment) in moments {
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
         UNION ALL SELECT concat_ws(' ', id, quantity, locked_gold, sold_value, fees_paid)
             FROM market_orders
         UNION ALL SELECT concat_ws(' ', id, kind, quantity, price, buyer, seller, fees)
             FROM trades
         UNION ALL SELECT territories::text FROM territories
         UNION ALL SELECT territory_pieces::text FROM territory_pieces
         UNION ALL SELECT siege_sides::text FROM siege_sides
         UNION ALL SELECT concat_ws(' ', id, main_tab_name) FROM characters
         UNION ALL SELECT guilds::text FROM guilds
         UNION ALL SELECT guild_roles::text FROM guild_roles
         UNION ALL SELECT guild_people::text FROM guild_people
         UNION ALL SELECT guild_log::text FROM guild_log
         UNION ALL SELECT guild_expelled::text FROM guild_expelled
         UNION ALL SELECT vault_tabs::text FROM vault_tabs
         UNION ALL SELECT tab_access::text FROM tab_access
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
        let bow = anna
            .inventory
            .items()
            .find(|(_, it)| it.id == ItemId::RunicRecurve);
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
        let moments = [
            ("sack_written", "sacks", "BEFORE INSERT OR UPDATE"),
            ("person_written", "characters", "AFTER UPDATE"),
            ("item_logged", "item_log", "AFTER INSERT"),
            ("item_deleted", "items", "AFTER DELETE"),
            ("item_written", "items", "AFTER INSERT OR UPDATE"),
            ("sack_deleted", "sacks", "AFTER DELETE"),
            ("total_written", "gold_totals", "AFTER INSERT OR UPDATE"),
        ];
        cut_short(&pool, &changes, &moments).await;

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

/// 2027, and long before any order ends.
const NOW: u64 = 1_800_000_000;

/// The markets with a few people, as the game holds them between two saves.
#[derive(Default)]
struct Market {
    exchange: Exchange,
    ledger: Ledger,
}

impl Market {
    /// Somebody does something at the market. Who is not here is paid by the
    /// next save.
    fn visit(
        &mut self,
        person: &mut Character,
        act: impl FnOnce(&mut Exchange, &mut Customer, &mut Ledger) -> Result<Receipt, Refusal>,
    ) {
        let mut customer = Customer {
            id: person.id,
            market: MarketId::Market,
            rate: Rate(500),
            inventory: person.inventory.clone(),
            gold: person.gold,
        };
        act(&mut self.exchange, &mut customer, &mut self.ledger).expect("the market accepts");
        person.inventory = customer.inventory;
        person.gold = customer.gold;
        number_items(&mut person.inventory);
        for notice in self.exchange.take_notices() {
            if notice.gold > 0 {
                self.exchange.credit(notice.person, notice.gold);
            }
        }
    }

    /// Everything to save, with these people.
    fn changes(&mut self, people: &[&Character]) -> Changes {
        let market = self.exchange.take_changes(|item| {
            item.serial.get_or_insert_with(|| Uuid::new_v4().as_u128());
        });
        Changes {
            characters: people.iter().copied().cloned().collect(),
            market,
            ledger: Some(self.ledger),
            ..Changes::default()
        }
    }
}

/// Everything in the markets, as text.
fn contents(exchange: &Exchange) -> Vec<String> {
    let mut all: Vec<_> = MarketId::ALL
        .into_iter()
        .flat_map(|market| exchange.book(market).iter())
        .map(|order| {
            let mut order = order.clone();
            order.items.sort_by_key(|item| item.serial);
            format!("{order:?}")
        })
        .chain(exchange.items().map(|item| format!("{item:?}")))
        .collect();
    all.sort();
    all
}

async fn person(pool: &PgPool, name: &str) -> Character {
    let id = create_account(pool, name, "impronta").await.unwrap();
    load(pool, id).await.unwrap()
}

#[test]
fn a_sale_cut_in_half_never_happened() {
    with_database(|pool| async move {
        let mut anna = person(&pool, "Anna").await;
        let mut bruno = person(&pool, "Bruno").await;
        let mut carla = person(&pool, "Carla").await;
        let mut dario = person(&pool, "Dario").await;
        let mut market = Market::default();
        let wood = ItemId::LightWood;

        // With a rune on it the bow is not as new, and who asks for one does not
        // get it.
        let armed = bruno
            .inventory
            .items()
            .find(|(_, item)| item.id == ItemId::RunicRecurve);
        let (place, armed) = armed.expect("a bow in the bag");
        assert!(bruno.inventory.discard(place, armed.id));
        assert!(bruno.inventory.put(place, Item::new(armed.id)));
        number_items(&mut bruno.inventory);
        save(&pool, &bruno).await.unwrap();

        // Carla sells wood and Dario wants a bow. Then they both leave.
        assert!(carla.inventory.add(Item::stack(wood, 40)));
        number_items(&mut carla.inventory);
        save(&pool, &carla).await.unwrap();
        market.visit(&mut carla, |exchange, who, ledger| {
            let goods = Goods::Pieces {
                kind: wood,
                count: 40,
            };
            exchange.place_sale(who, goods, 5, NOW, ledger)
        });
        market.visit(&mut dario, |exchange, who, ledger| {
            exchange.place_request(who, ItemId::RunicRecurve, 1, 300, NOW, ledger)
        });
        let first = market.changes(&[&carla, &dario]);
        write(&pool, &first).await.unwrap();
        check_gold(&pool).await;
        let saved = load_world(&pool).await.unwrap().exchange;
        assert_eq!(contents(&saved), contents(&market.exchange));
        let all = serials(&pool).await;

        // In the same step: Anna buys a part of the wood, Bruno sells his bow to
        // Dario, and Anna puts her staff on sale.
        market.visit(&mut anna, |exchange, who, ledger| {
            exchange.buy(who, wood, 12, 60, ledger)
        });
        let (Place::Bag(bow_at), bow) = bruno
            .inventory
            .items()
            .find(|(_, item)| item.id == ItemId::RunicRecurve)
            .expect("a bow")
        else {
            panic!("the bow is in the bag");
        };
        market.visit(&mut bruno, |exchange, who, ledger| {
            let goods = Goods::Single {
                slot: bow_at as u8,
                kind: ItemId::RunicRecurve,
            };
            exchange.sell(who, goods, 300, ledger)
        });
        market.visit(&mut anna, |exchange, who, ledger| {
            let goods = Goods::Single {
                slot: 1,
                kind: ItemId::RunicCrook,
            };
            exchange.place_sale(who, goods, 100, NOW, ledger)
        });
        let changes = market.changes(&[&anna, &bruno]);
        assert_eq!(changes.market.credits, [(carla.id, 57)]);
        let moments = [
            ("addition_marked", "last_addition", "AFTER UPDATE"),
            ("person_written", "characters", "AFTER UPDATE"),
            ("order_written", "market_orders", "BEFORE INSERT OR UPDATE"),
            ("item_logged", "item_log", "AFTER INSERT"),
            ("item_written", "items", "AFTER INSERT OR UPDATE"),
            ("order_deleted", "market_orders", "AFTER DELETE"),
            ("sale_written", "trades", "AFTER INSERT"),
            ("total_written", "gold_totals", "AFTER INSERT OR UPDATE"),
        ];
        cut_short(&pool, &changes, &moments).await;

        // The Gold of who is not there is already theirs.
        carla.gold.add(57);
        for person in [&anna, &bruno, &carla, &dario] {
            assert_eq!(&load(&pool, person.id).await.unwrap(), person);
        }
        let saved = load_world(&pool).await.unwrap().exchange;
        assert_eq!(contents(&saved), contents(&market.exchange));
        let last = saved.last_price(MarketId::Market, wood);
        assert_eq!(last, Some(5));
        // The very same bow waits for Dario.
        let waiting: Vec<_> = saved.stored(dario.id, MarketId::Market).collect();
        assert_eq!(waiting, [bow]);
        // Nothing disappeared, and only the wood that was divided is new.
        let now = serials(&pool).await;
        assert!(all.iter().all(|id| now.contains(id)));
        assert_eq!(now.len(), all.len() + 1);

        // The answer was lost and the save is repeated: nobody is paid twice.
        let once = snapshot(&pool).await;
        write(&pool, &changes).await.unwrap();
        assert_eq!(snapshot(&pool).await, once);
        check_gold(&pool).await;
    });
}

#[test]
fn what_is_collected_or_cancelled_is_only_in_the_bag() {
    with_database(|pool| async move {
        let mut anna = person(&pool, "Anna").await;
        let mut market = Market::default();
        market.visit(&mut anna, |exchange, who, ledger| {
            let goods = Goods::Single {
                slot: 0,
                kind: ItemId::RunicRecurve,
            };
            exchange.place_sale(who, goods, 100, NOW, ledger)
        });
        let changes = market.changes(&[&anna]);
        write(&pool, &changes).await.unwrap();
        let order = market.exchange.book(MarketId::Market).of(anna.id).next();
        let order = order.expect("her order").id;

        market.visit(&mut anna, |exchange, who, _| exchange.cancel(who, order));
        let changes = market.changes(&[&anna]);
        write(&pool, &changes).await.unwrap();
        let saved = load_world(&pool).await.unwrap().exchange;
        assert_eq!(saved.stored(anna.id, MarketId::Market).count(), 1);
        assert_eq!(count(&pool, "SELECT count(*) FROM market_orders").await, 0);

        market.visit(&mut anna, |exchange, who, _| exchange.collect(who, None));
        let changes = market.changes(&[&anna]);
        write(&pool, &changes).await.unwrap();
        assert_eq!(load(&pool, anna.id).await.unwrap(), anna);
        let saved = load_world(&pool).await.unwrap().exchange;
        assert_eq!(saved.items().count(), 0);
        assert_eq!(count(&pool, "SELECT count(*) FROM items").await, 7);
        check_gold(&pool).await;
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
            "UPDATE items SET vault = 0, vault_city = 'start' WHERE kind = 'runic_recurve'",
            // Nowhere.
            "UPDATE items SET bag = NULL WHERE kind = 'runic_recurve'",
            // In a vault of no city, and out of the vault.
            "UPDATE items SET bag = NULL, vault = 0 WHERE kind = 'runic_recurve'",
            "UPDATE items SET bag = NULL, vault = 48, vault_city = 'start' WHERE kind = 'runic_recurve'",
            // Two items in the same slot.
            "UPDATE items SET bag = NULL, vault = 0, vault_city = 'start' WHERE bag IS NOT NULL",
            // Of nobody, and in a sack that is not there.
            "UPDATE items SET owner = NULL WHERE kind = 'runic_recurve'",
            "UPDATE items SET owner = NULL, bag = NULL, sack = gen_random_uuid()
             WHERE kind = 'runic_recurve'",
            // In an order that is not there, or to collect in no market, or both in
            // a bag and to collect.
            "UPDATE items SET owner = NULL, bag = NULL, market_order = 1 WHERE kind = 'runic_recurve'",
            "UPDATE items SET owner = NULL, bag = NULL, collector = owner WHERE kind = 'runic_recurve'",
            "UPDATE items SET collector = owner, collect_market = 'market' WHERE kind = 'runic_recurve'",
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
        assert_eq!(spells(&anna, HELMET), [SpellId::Purify]);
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
        sqlx::query("UPDATE items SET spells = '{laser,runic_wave}' WHERE kind = 'runic_sabre'")
            .execute(&pool)
            .await
            .unwrap();
        let anna = load(&pool, id).await.unwrap().inventory;
        let mut expected = spells(&Inventory::default(), HAND);
        expected[1] = SpellId::RunicWave;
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
                "UPDATE items SET quantity = 2 WHERE kind = 'runic_recurve'",
                "UPDATE items SET quantity = 1",
            ),
            (
                "UPDATE items SET created_by = 'due parole' WHERE kind = 'runic_recurve'",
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
        sqlx::query("UPDATE items SET kind = 'laser' WHERE kind = 'runic_recurve'")
            .execute(&pool)
            .await
            .unwrap();
        assert!(load(&pool, id).await.is_err());
        assert_eq!(count(&pool, "SELECT count(*) FROM items").await, 7);
    });
}

#[test]
fn rarity_wear_and_a_broken_rune_stay_on_the_item() {
    with_database(|pool| async move {
        let id = create_account(&pool, "Usurata", "impronta").await.unwrap();
        let mut character = load(&pool, id).await.unwrap();
        let mut weapon = Item::new(ItemId::RunicRod);
        weapon.rune = Some(Rune::Fire);
        weapon.rune_broken = true;
        weapon.rarity = Rarity::Excellent;
        weapon.durability = 1_234;
        assert!(character.inventory.add(weapon));
        number_items(&mut character.inventory);

        save(&pool, &character).await.unwrap();
        assert_eq!(load(&pool, id).await.unwrap(), character);
    });
}

#[test]
fn a_rune_stays_on_its_weapon_across_saves() {
    with_database(|pool| async move {
        let id = create_account(&pool, "Runata", "impronta").await.unwrap();
        let mut character = load(&pool, id).await.unwrap();
        let mut weapon = Item::new(ItemId::RunicFlamberge);
        weapon.rune = Some(Rune::Holy);
        assert!(character.inventory.add(weapon));
        number_items(&mut character.inventory);
        let weapon_place = character
            .inventory
            .items()
            .find_map(|(place, item)| (item.id == ItemId::RunicFlamberge).then_some(place))
            .unwrap();

        save(&pool, &character).await.unwrap();
        assert_eq!(load(&pool, id).await.unwrap(), character);

        // The rune is tied to the item when it changes equipment slot.
        assert!(character.inventory.swap(weapon_place, HAND, None));
        save(&pool, &character).await.unwrap();
        assert_eq!(load(&pool, id).await.unwrap(), character);
        let held = character.inventory.weapon_item().unwrap();
        assert_eq!(held.id, ItemId::RunicFlamberge);
        assert_eq!(held.rune, Some(Rune::Holy));

        sqlx::query("UPDATE items SET rune = 'retired_rune' WHERE kind = $1")
            .bind(ItemId::RunicFlamberge.key())
            .execute(&pool)
            .await
            .unwrap();
        let safe = load(&pool, id).await.unwrap();
        assert_eq!(safe.inventory.weapon_rune(false), None);
    });
}

/// The column keeps the key of the loose item, so a new rune needs no
/// migration: it is enough that the game knows its item.
#[test]
fn every_rune_stays_on_its_weapon_and_in_the_bag_across_saves() {
    with_database(|pool| async move {
        for (index, rune) in Rune::ALL.into_iter().enumerate() {
            let id = create_account(&pool, &format!("Runa{index}"), "impronta")
                .await
                .unwrap();
            let mut character = load(&pool, id).await.unwrap();
            // Without what everybody starts with, which has runes of its own.
            character.inventory = Inventory::empty();
            let mut weapon = Item::new(ItemId::RunicRod);
            weapon.rune = Some(rune);
            weapon.rune_broken = index % 2 == 1;
            assert!(character.inventory.add(weapon));
            assert!(character.inventory.add(Item::new(rune.item())));
            number_items(&mut character.inventory);

            save(&pool, &character).await.unwrap();
            assert_eq!(load(&pool, id).await.unwrap(), character, "{rune:?}");

            let stored: Vec<String> = sqlx::query_scalar(
                "SELECT rune FROM items WHERE owner = $1 AND rune IS NOT NULL ORDER BY id",
            )
            .bind(id as i64)
            .fetch_all(&pool)
            .await
            .unwrap();
            assert_eq!(stored, [rune.item().key()], "{rune:?}");
            let loose = load(&pool, id).await.unwrap().inventory;
            assert_eq!(loose.count(rune.item()), 1, "{rune:?}");
            let worn: Vec<_> = loose
                .items()
                .filter(|(_, item)| item.id.is_runic())
                .collect();
            assert_eq!(worn[0].1.rune, Some(rune), "{rune:?}");
            assert_eq!(worn[0].1.rune_broken, index % 2 == 1, "{rune:?}");
        }
    });
}

/// The territory with these pieces, and the rest of the slots empty.
fn held(owner: SideId, standing: &[(usize, f32)]) -> SavedTerritory {
    let mut pieces = [None; SLOTS];
    for (slot, health) in standing {
        pieces[*slot] = Some(*health);
    }
    SavedTerritory { owner, pieces }
}

fn members(list: &[(&Character, SideId, SideRank)]) -> Sides {
    let mut sides = Sides::default();
    for (person, id, rank) in list {
        sides.0.insert(
            person.id,
            Side {
                id: *id,
                rank: *rank,
            },
        );
    }
    sides
}

/// Two people, their guilds and a standing base of the Wolves, saved. The second
/// one carries the banner that a conquest costs. Returns them and what the
/// conquest changes.
async fn before_a_conquest(pool: &PgPool) -> (Character, Character, Changes, Changes) {
    let anna = person(pool, "Anna").await;
    let mut bruno = person(pool, "Bruno").await;
    assert!(bruno.inventory.add(Item::new(ItemId::FieldBanner)));
    number_items(&mut bruno.inventory);
    let before = Changes {
        characters: vec![bruno.clone()],
        territory: Some(held(
            SideId::Wolves,
            &[(0, 300.0), (1, 40.0), (7, 200.0), (11, 10.0)],
        )),
        sides: Some(members(&[
            (&anna, SideId::Wolves, SideRank::Leader),
            (&bruno, SideId::Ravens, SideRank::Recruit),
        ])),
        ..Changes::default()
    };
    write(pool, &before).await.unwrap();

    let mut conqueror = bruno.clone();
    assert!(conqueror.inventory.take(ItemId::FieldBanner, 1));
    let after = Changes {
        characters: vec![conqueror],
        // One piece has fallen, one is new and one took some blows.
        territory: Some(held(
            SideId::Ravens,
            &[(0, 120.0), (2, 300.0), (7, 200.0), (11, 10.0)],
        )),
        sides: Some(members(&[(&bruno, SideId::Ravens, SideRank::Leader)])),
        ..Changes::default()
    };
    (anna, bruno, before, after)
}

/// What is read must be what these changes wrote.
async fn assert_saved(pool: &PgPool, changes: &Changes) {
    let world = load_world(pool).await.unwrap();
    assert_eq!(Some(world.territory), changes.territory);
    assert_eq!(Some(world.sides), changes.sides);
    for character in &changes.characters {
        assert_eq!(&load(pool, character.id).await.unwrap(), character);
    }
}

#[test]
fn a_conquest_is_read_back_with_the_banner_gone() {
    with_database(|pool| async move {
        let (anna, _, before, after) = before_a_conquest(&pool).await;
        assert_saved(&pool, &before).await;
        write(&pool, &after).await.unwrap();
        assert_saved(&pool, &after).await;
        assert_eq!(load(&pool, anna.id).await.unwrap(), anna);
        let banners = "SELECT count(*) FROM items WHERE kind = 'field_banner'";
        assert_eq!(count(&pool, banners).await, 0);
    });
}

#[test]
fn a_conquest_cut_in_half_never_happened() {
    with_database(|pool| async move {
        let (_, _, before, after) = before_a_conquest(&pool).await;
        let moments = [
            ("person_written", "characters", "AFTER UPDATE"),
            ("item_deleted", "items", "AFTER DELETE"),
            ("owner_written", "territories", "AFTER INSERT OR UPDATE"),
            ("pieces_deleted", "territory_pieces", "AFTER DELETE"),
            ("pieces_written", "territory_pieces", "AFTER INSERT"),
            ("members_deleted", "siege_sides", "AFTER DELETE"),
            ("members_written", "siege_sides", "AFTER INSERT"),
        ];
        assert_saved(&pool, &before).await;
        // Nothing of the conquest stays at any of these moments.
        cut_short(&pool, &after, &moments).await;
        assert_saved(&pool, &after).await;
    });
}

#[test]
fn an_unknown_guild_stops_the_world_from_loading() {
    with_database(|pool| async move {
        before_a_conquest(&pool).await;
        for (spoil, mend) in [
            (
                "UPDATE territories SET owner = 'draghi'",
                "UPDATE territories SET owner = 'lupi'",
            ),
            (
                "UPDATE siege_sides SET guild = 'draghi'",
                "UPDATE siege_sides SET guild = 'lupi'",
            ),
        ] {
            run(&pool, spoil.to_owned()).await;
            assert!(load_world(&pool).await.is_err(), "{spoil}");
            run(&pool, mend.to_owned()).await;
            load_world(&pool).await.unwrap();
        }
    });
}

#[test]
fn who_was_here_before_the_territories_loses_nothing() {
    with_database(|pool| async move {
        let mut anna = person(&pool, "Anna").await;
        anna.gold = Gold(4321);
        assert!(anna.inventory.add(Item::stack(ItemId::LightWood, 12)));
        number_items(&mut anna.inventory);
        save(&pool, &anna).await.unwrap();
        // The tables as they were.
        let old = "DROP TABLE siege_sides, territory_pieces, territories;";
        // The name that the guilds take from them later.
        let renamed = "ALTER TABLE guild_members RENAME TO siege_sides;";
        let territories = include_str!("../migrations/0011_territories.sql");
        for change in [old, territories, renamed] {
            sqlx::raw_sql(change).execute(&pool).await.unwrap();
        }
        assert_eq!(load(&pool, anna.id).await.unwrap(), anna);
        let world = load_world(&pool).await.unwrap();
        assert_eq!(world.territory, Territory::default().saved());
        assert_eq!(world.sides, Sides::default());
    });
}

#[test]
fn an_empty_database_has_the_territory_of_the_beginning() {
    with_database(|pool| async move {
        let world = load_world(&pool).await.unwrap();
        assert_eq!(world.territory, Territory::default().saved());
        assert_eq!(world.sides, Sides::default());
        assert_eq!(world.guilds.iter().count(), 0);
        assert_eq!(world.last_tab, 0);
    });
}

/// A guild with only its leader and no tab.
fn found(guilds: &mut Guilds, leader: &Character, name: &str) -> GuildId {
    let id = guilds.next_id();
    let member = GuildMember::new(leader.id, &leader.name, RoleId::LEADER, now());
    let guild = Guild::new(id, name, 3, ItemId::RunicRecurve, member, now()).unwrap();
    guilds.insert(guild);
    id
}

/// Gives a guild a tab with these items in its first slots.
fn add_tab(guilds: &mut Guilds, guild: GuildId, id: u64, items: &[Item]) -> TabId {
    let look = TabLook::new("Per tutti", ItemId::LightWood, 0);
    let mut tab = Tab::new(TabId(id), look);
    let guild = guilds.get_mut(guild).unwrap();
    tab.access = guild.first_access();
    for (slot, item) in tab.items.iter_mut().zip(items) {
        *slot = Some(*item);
    }
    guild.tabs.push(tab);
    TabId(id)
}

fn numbered(id: ItemId) -> Item {
    let mut item = Item::new(id);
    item.serial = Some(Uuid::new_v4().as_u128());
    item
}

/// What to save of a tab of a guild.
fn saved_tab(guilds: &Guilds, guild: GuildId, id: TabId) -> SavedTab {
    let tabs = &guilds.get(guild).unwrap().tabs;
    let position = tabs.iter().position(|tab| tab.id == id).unwrap();
    SavedTab {
        owner: TabOwner::Guild(guild),
        position: position as u32,
        tab: tabs[position].clone(),
    }
}

fn all_guilds(guilds: &Guilds) -> Vec<Guild> {
    guilds.iter().cloned().collect()
}

#[test]
fn a_guild_with_its_tabs_is_read_back() {
    with_database(|pool| async move {
        let mut anna = person(&pool, "Anna").await;
        let bruno = person(&pool, "Bruno").await;
        let carla = person(&pool, "Carla").await;

        let mut guilds = Guilds::default();
        let id = found(&mut guilds, &anna, "Lupi di Brina");
        let member = GuildMember::new(bruno.id, "Bruno", RoleId::RECRUIT, now());
        let joined = guilds
            .change(id, |guild| guild.join(member, "Anna"))
            .unwrap();
        guilds.log(id, "Bruno", joined);
        let added = guilds
            .change(id, |guild| guild.add_role(anna.id, "Magazziniere", 4))
            .unwrap();
        guilds.log(id, "Anna", added);
        let message = guilds
            .change(id, |guild| guild.set_message(anna.id, "Stasera alle 21"))
            .unwrap();
        guilds.log(id, "Anna", message);
        let shared = add_tab(&mut guilds, id, 1, &[numbered(ItemId::RunicRecurve)]);
        for what in [
            LogEvent::TabBought {
                tab: "Armi".to_owned(),
                gold: 4000,
            },
            LogEvent::Put {
                tab: "Per tutti".to_owned(),
                item: ItemId::RunicRecurve,
                count: 1,
            },
        ] {
            guilds.log(id, "Anna", what);
        }
        guilds.note_expelled(carla.id, "Lupi di Brina");

        anna.tabs.main = Some(TabLook::new("Mia", ItemId::RunicRecurve, 2));
        let mut wood = Item::stack(ItemId::LightWood, 30);
        wood.serial = Some(Uuid::new_v4().as_u128());
        for (tab, name) in [(2, "Materiali"), (3, "Vuota")] {
            let look = TabLook::new(name, ItemId::LightWood, 1);
            anna.tabs.tabs.push(Tab::new(TabId(tab), look));
        }
        anna.tabs.tabs[0].items[47] = Some(wood);
        let own = anna.tabs.tabs.iter().enumerate();
        let mut tabs: Vec<SavedTab> = own
            .map(|(position, tab)| SavedTab {
                owner: TabOwner::Character(anna.id),
                position: position as u32,
                tab: tab.clone(),
            })
            .collect();
        tabs.push(saved_tab(&guilds, id, shared));
        let expected = all_guilds(&guilds);
        let (lines, _) = guilds.log_page(id, None);
        let changes = Changes {
            characters: vec![anna.clone()],
            guilds: guilds.take_changes(),
            tabs,
            ..Changes::default()
        };

        // Twice: what is written again changes nothing.
        for _ in 0..2 {
            write(&pool, &changes).await.unwrap();
            let mut world = load_world(&pool).await.unwrap();
            assert_eq!(all_guilds(&world.guilds), expected);
            assert_eq!(world.guilds.log_page(id, None), (lines.clone(), true));
            assert_eq!(world.guilds.take_expelled(carla.id), wolves());
            assert_eq!(world.last_tab, 3);
            assert_eq!(load(&pool, anna.id).await.unwrap(), anna);
        }

        // A guild that changed without its tabs keeps what is in them.
        guilds.seen(bruno.id, now() + 100);
        assert_eq!(guilds.take_expelled(carla.id), wolves());
        let expected = all_guilds(&guilds);
        let seen = Changes {
            guilds: guilds.take_changes(),
            ..Changes::default()
        };
        write(&pool, &seen).await.unwrap();
        let mut world = load_world(&pool).await.unwrap();
        assert_eq!(all_guilds(&world.guilds), expected);
        assert_eq!(world.guilds.take_expelled(carla.id), None);
        // And so does a character saved on their own.
        save(&pool, &anna).await.unwrap();
        assert_eq!(load(&pool, anna.id).await.unwrap(), anna);

        // The lines that are too old go away when the server starts.
        run(&pool, "UPDATE guild_log SET at = at - 3000000".to_owned()).await;
        load_world(&pool).await.unwrap();
        assert_eq!(count(&pool, "SELECT count(*) FROM guild_log").await, 0);
    });
}

fn wolves() -> Option<String> {
    Some("Lupi di Brina".to_owned())
}

#[test]
fn an_item_on_its_way_to_the_guild_is_in_exactly_one_place() {
    with_database(|pool| async move {
        let mut anna = person(&pool, "Anna").await;
        let mut guilds = Guilds::default();
        let id = found(&mut guilds, &anna, "Lupi di Brina");
        let shared = add_tab(&mut guilds, id, 1, &[]);
        let before = Changes {
            guilds: guilds.take_changes(),
            ..Changes::default()
        };
        write(&pool, &before).await.unwrap();

        let (place, bow) = anna
            .inventory
            .items()
            .find(|(_, item)| item.id == ItemId::RunicRecurve)
            .expect("a bow");
        assert!(anna.inventory.discard(place, bow.id));
        let tab = guilds.get_mut(id).unwrap().tab_mut(shared).unwrap();
        tab.items[3] = Some(bow);
        let put = LogEvent::Put {
            tab: "Per tutti".to_owned(),
            item: ItemId::RunicRecurve,
            count: 1,
        };
        guilds.log(id, "Anna", put);
        let changes = Changes {
            characters: vec![anna.clone()],
            tabs: vec![saved_tab(&guilds, id, shared)],
            guilds: guilds.take_changes(),
            ..Changes::default()
        };
        let moments = [
            ("members_written", "guild_people", "AFTER INSERT"),
            ("tab_written", "vault_tabs", "AFTER INSERT OR UPDATE"),
            ("person_written", "characters", "AFTER UPDATE"),
            ("item_logged", "item_log", "AFTER INSERT"),
            ("item_written", "items", "AFTER INSERT OR UPDATE"),
            ("line_written", "guild_log", "AFTER INSERT"),
        ];
        let all = serials(&pool).await;
        cut_short(&pool, &changes, &moments).await;
        assert_eq!(serials(&pool).await, all);
        assert_eq!(load(&pool, anna.id).await.unwrap(), anna);
        let world = load_world(&pool).await.unwrap();
        assert_eq!(all_guilds(&world.guilds), all_guilds(&guilds));

        // And back to the bag.
        let tab = guilds.get_mut(id).unwrap().tab_mut(shared).unwrap();
        let bow = tab.items[3].take().unwrap();
        assert!(anna.inventory.add(bow));
        let changes = Changes {
            characters: vec![anna.clone()],
            tabs: vec![saved_tab(&guilds, id, shared)],
            guilds: guilds.take_changes(),
            ..Changes::default()
        };
        cut_short(&pool, &changes, &moments[..5]).await;
        assert_eq!(serials(&pool).await, all);
        assert_eq!(load(&pool, anna.id).await.unwrap(), anna);
        let in_tabs = "SELECT count(*) FROM items WHERE tab IS NOT NULL";
        assert_eq!(count(&pool, in_tabs).await, 0);
    });
}

#[test]
fn two_guilds_never_have_the_same_name() {
    with_database(|pool| async move {
        let anna = person(&pool, "Anna").await;
        let bruno = person(&pool, "Bruno").await;
        let mut guilds = Guilds::default();
        found(&mut guilds, &anna, "Lupi di Brina");
        let first = Changes {
            guilds: guilds.take_changes(),
            ..Changes::default()
        };
        write(&pool, &first).await.unwrap();
        found(&mut guilds, &bruno, "LUPI DI BRINA");
        let second = Changes {
            guilds: guilds.take_changes(),
            ..Changes::default()
        };
        assert!(write(&pool, &second).await.is_err());
        assert_eq!(count(&pool, "SELECT count(*) FROM guilds").await, 1);
        assert_eq!(count(&pool, "SELECT count(*) FROM guild_people").await, 1);
    });
}

#[test]
fn a_disbanded_guild_leaves_nothing_behind_but_what_was_taken() {
    with_database(|pool| async move {
        let mut anna = person(&pool, "Anna").await;
        let mut guilds = Guilds::default();
        let id = found(&mut guilds, &anna, "Lupi di Brina");
        let shared = add_tab(&mut guilds, id, 1, &[numbered(ItemId::RunicRecurve)]);
        guilds.log(id, "Anna", LogEvent::Created);
        let before = Changes {
            tabs: vec![saved_tab(&guilds, id, shared)],
            guilds: guilds.take_changes(),
            ..Changes::default()
        };
        write(&pool, &before).await.unwrap();
        let all = serials(&pool).await;

        // In one step: the last item is taken, the guild goes, and another one
        // takes its name and its leader.
        let tab = guilds.get_mut(id).unwrap().tab_mut(shared).unwrap();
        let bow = tab.items[0].take().unwrap();
        assert!(anna.inventory.add(bow));
        assert!(guilds.remove(id).is_some());
        found(&mut guilds, &anna, "Lupi di Brina");
        let changes = Changes {
            characters: vec![anna.clone()],
            guilds: guilds.take_changes(),
            ..Changes::default()
        };
        let moments = [
            ("guild_deleted", "guilds", "AFTER DELETE"),
            ("guild_written", "guilds", "AFTER INSERT"),
            ("person_written", "characters", "AFTER UPDATE"),
            ("item_written", "items", "AFTER INSERT OR UPDATE"),
        ];
        cut_short(&pool, &changes, &moments).await;

        assert_eq!(serials(&pool).await, all);
        assert_eq!(load(&pool, anna.id).await.unwrap(), anna);
        let world = load_world(&pool).await.unwrap();
        assert_eq!(all_guilds(&world.guilds), all_guilds(&guilds));
        for table in [
            "SELECT count(*) FROM vault_tabs",
            "SELECT count(*) FROM tab_access",
            "SELECT count(*) FROM guild_log",
        ] {
            assert_eq!(count(&pool, table).await, 0, "{table}");
        }
    });
}

#[test]
fn who_was_here_before_the_guilds_loses_nothing() {
    with_database(|pool| async move {
        let mut anna = person(&pool, "Anna").await;
        anna.gold = Gold(4321);
        assert!(anna.inventory.add(Item::stack(ItemId::LightWood, 12)));
        number_items(&mut anna.inventory);
        assert!(anna.inventory.swap(Place::Bag(0), Place::Vault(7), None));
        let sides = members(&[(&anna, SideId::Ravens, SideRank::Leader)]);
        let changes = Changes {
            characters: vec![anna.clone()],
            sides: Some(sides.clone()),
            ..Changes::default()
        };
        write(&pool, &changes).await.unwrap();
        let all = serials(&pool).await;
        // The tables as they were.
        let old = "
            ALTER TABLE items
                DROP CONSTRAINT items_one_place,
                DROP CONSTRAINT items_one_holder,
                DROP COLUMN tab,
                DROP COLUMN tab_slot,
                ADD CONSTRAINT items_one_place
                    CHECK (num_nonnulls(bag, worn, vault, sack, market_order, collector) = 1),
                ADD CONSTRAINT items_one_holder
                    CHECK (num_nonnulls(owner, sack, market_order, collector) = 1);
            ALTER TABLE characters
                DROP COLUMN main_tab_name,
                DROP COLUMN main_tab_icon,
                DROP COLUMN main_tab_color;
            DROP TABLE tab_access, vault_tabs, guild_log, guild_expelled, guild_people,
                guild_roles, guilds;
            ALTER TABLE siege_sides RENAME TO guild_members;";
        for change in [
            old,
            include_str!("../migrations/0012_guilds.sql"),
            include_str!("../migrations/0013_guild_treasury.sql"),
        ] {
            sqlx::raw_sql(change).execute(&pool).await.unwrap();
        }
        assert_eq!(load(&pool, anna.id).await.unwrap(), anna);
        assert_eq!(serials(&pool).await, all);
        let world = load_world(&pool).await.unwrap();
        assert_eq!(world.sides, sides);
        assert_eq!(world.guilds.iter().count(), 0);
    });
}
