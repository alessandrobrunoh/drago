//! What left the game becomes something that is still there, and nothing is lost.

mod common;

use std::fmt::Write;

use common::Database;
use drago_rules::items::{
    catalog::{ItemId, MarketId, Rune, Slot},
    inventory::{Item, Place, Signature},
    rarity::Rarity,
};
use drago_server::storage::{load, load_world, open};
use sqlx::PgPool;
use uuid::Uuid;

/// Old family, the one that takes its place now, and the rune it gets.
type Family = (&'static str, &'static str, Option<&'static str>);

const FIRE: Option<&str> = Some("fire_rune");
const STONE: Option<&str> = Some("stone_rune");
const HOLY: Option<&str> = Some("holy_rune");

/// The weapons from before the runic ones. They go through two changes.
const WEAPONS: [Family; 36] = [
    ("sword", "runic_sabre", FIRE),
    ("crescent_blade", "runic_sabre", FIRE),
    ("lava_blade", "runic_sabre", FIRE),
    ("log_axe", "runic_sabre", FIRE),
    ("wheel_axe", "runic_sabre", FIRE),
    ("stag_axe", "runic_sabre", FIRE),
    ("dragon_spear", "runic_sabre", FIRE),
    ("banner_spear", "runic_sabre", FIRE),
    ("harpoon", "runic_sabre", FIRE),
    ("fangs", "runic_sabre", FIRE),
    ("thorn", "runic_sabre", FIRE),
    ("shears", "runic_sabre", FIRE),
    ("mace", "runic_sabre", STONE),
    ("war_bell", "runic_sabre", STONE),
    ("anvil", "runic_sabre", STONE),
    ("bow", "runic_longbow", FIRE),
    ("bone_bow", "runic_longbow", FIRE),
    ("hunting_harp", "runic_longbow", FIRE),
    ("crossbow", "runic_longbow", FIRE),
    ("nailer", "runic_longbow", FIRE),
    ("bellows", "runic_longbow", FIRE),
    ("fire_staff", "runic_rod", FIRE),
    ("brazier", "runic_rod", FIRE),
    ("lava_lantern", "runic_rod", FIRE),
    ("frost_staff", "runic_rod", FIRE),
    ("icicle", "runic_rod", FIRE),
    ("winter_mirror", "runic_rod", FIRE),
    ("shadow_staff", "runic_rod", FIRE),
    ("ash_book", "runic_rod", FIRE),
    ("raven_perch", "runic_rod", FIRE),
    ("holy_staff", "runic_rod", HOLY),
    ("dawn_chime", "runic_rod", HOLY),
    ("reliquary", "runic_rod", HOLY),
    ("root_staff", "runic_rod", HOLY),
    ("hive", "runic_rod", HOLY),
    ("mushroom_staff", "runic_rod", HOLY),
];

/// What was there until one item for each kind was left, and the ones that
/// stay: they only lose their old spells.
const KINDS: [Family; 13] = [
    ("runic_flamberge", "runic_sabre", None),
    ("runic_recurve", "runic_longbow", None),
    ("runic_crook", "runic_rod", None),
    ("cloth_hood", "plate_helmet", None),
    ("ice_helmet", "plate_helmet", None),
    ("leather_helmet", "plate_helmet", None),
    ("cloth_robe", "plate_armor", None),
    ("leather_jacket", "plate_armor", None),
    ("cloth_sandals", "plate_boots", None),
    ("leather_boots", "plate_boots", None),
    ("runic_sabre", "runic_sabre", None),
    ("plate_helmet", "plate_helmet", None),
    ("plate_boots", "plate_boots", None),
];

/// The places where each character keeps one old item.
const PLACES: usize = 6;
const BAG: usize = 0;
const WORN: usize = 1;
const VAULT: usize = 2;
const SACK: usize = 3;
const PICK_UP: usize = 4;
const ON_SALE: usize = 5;

struct Old {
    /// Number of the character that has it, and of its sack.
    id: u64,
    kind: String,
    new: ItemId,
    rune: Option<Rune>,
    market: MarketId,
}

impl Old {
    fn serial(&self, place: usize) -> u128 {
        u128::from(self.id) * PLACES as u128 + place as u128
    }

    fn slot(&self) -> Slot {
        self.new.def().slot.expect("something to wear")
    }

    /// Whether it changes: the orders on what stays go on.
    fn leaves(&self) -> bool {
        self.kind != self.new.key()
    }

    /// What the item in this place must be after the change.
    fn item(&self, place: usize) -> Item {
        let mut item = Item::new(self.new);
        item.rune = self.rune;
        item.rarity = Rarity::Good;
        item.durability = 1200;
        item.created_by = Signature::new("Ada");
        item.serial = Some(self.serial(place));
        item
    }

    /// Locked by its order to buy the old item.
    fn locked(&self) -> u64 {
        (10 + self.id) * 2
    }
}

/// One character for every old item of every tier.
fn old_items(families: &[Family]) -> Vec<Old> {
    let tiers = ["", "_2", "_3"];
    let all = families
        .iter()
        .flat_map(|family| tiers.map(|tier| (family, tier)));
    all.zip(1..)
        .map(|((&(old, new, rune), tier), id)| Old {
            id,
            kind: format!("{old}{tier}"),
            new: ItemId::from_key(&format!("{new}{tier}")).expect("an item of today"),
            rune: rune.map(|key| {
                ItemId::from_key(key)
                    .and_then(Rune::from_item)
                    .expect("a rune")
            }),
            market: MarketId::ALL[id as usize % MarketId::ALL.len()],
        })
        .collect()
}

/// The rows of the game before the change, with everything a character can do
/// with an old item.
fn rows(old: &Old) -> String {
    let Old { id, kind, .. } = old;
    let market = old.market.key();
    let slot = old.slot().key();
    let sack = Uuid::from_u128(u128::from(*id));
    let (sell, buy) = (id * 2, id * 2 + 1);
    let price = 10 + id;
    let locked = old.locked();
    let mut rows = format!(
        "INSERT INTO accounts (id, name, password) OVERRIDING SYSTEM VALUE
             VALUES ({id}, 'p{id}', 'impronta');
         INSERT INTO characters (id, account, name) OVERRIDING SYSTEM VALUE
             VALUES ({id}, {id}, 'p{id}');
         UPDATE characters SET main_tab_name = 'Mia', main_tab_icon = '{kind}', main_tab_color = 1
             WHERE id = {id};
         INSERT INTO vault_tabs (id, owner, position, name, icon, color)
             VALUES ({id}, {id}, 0, 'Armi', '{kind}', 2);
         INSERT INTO sacks (id, name, x, y, gold, seconds)
             VALUES ('{sack}', 'p{id}', 1, 2, {id}, 60);
         INSERT INTO market_orders (id, market, owner, side, kind, price, quantity, locked_gold,
                 fee_rate, sold_value, fees_paid, created_at) VALUES
             ({sell}, '{market}', {id}, 'sell', '{kind}', 100, 1, 0, 250, 0, 0, now()),
             ({buy}, '{market}', {id}, 'buy', '{kind}', {price}, 2, {locked}, 250, 0, 0, now());
         INSERT INTO trades (market, kind, quantity, price, buyer, seller, fees)
             VALUES ('{market}', '{kind}', 1, 100, {id}, {id}, 0);
         INSERT INTO item_log (item, kind, character, is_gain)
             VALUES ('{sack}', '{kind}', {id}, true);"
    );
    let places = [
        (
            BAG,
            format!("{id}, NULL, 0, NULL, NULL, NULL, NULL, NULL, NULL"),
        ),
        (
            WORN,
            format!("{id}, NULL, NULL, '{slot}', NULL, NULL, NULL, NULL, NULL"),
        ),
        (
            VAULT,
            format!("{id}, NULL, NULL, NULL, 0, 'start', NULL, NULL, NULL"),
        ),
        (
            SACK,
            format!("NULL, '{sack}', NULL, NULL, NULL, NULL, NULL, NULL, NULL"),
        ),
        (
            PICK_UP,
            format!("NULL, NULL, NULL, NULL, NULL, NULL, NULL, {id}, '{market}'"),
        ),
        (
            ON_SALE,
            format!("NULL, NULL, NULL, NULL, NULL, NULL, {sell}, NULL, NULL"),
        ),
    ];
    for (place, columns) in places {
        let serial = Uuid::from_u128(old.serial(place));
        write!(
            rows,
            "INSERT INTO items (id, kind, owner, sack, bag, worn, vault, vault_city,
                     market_order, collector, collect_market, spells, quantity, created_by,
                     rune, rarity, durability, rune_broken)
                 VALUES ('{serial}', '{kind}', {columns}, '{{slash,runic_dance}}', 1, 'Ada',
                     NULL, 'good', 1200, false);"
        )
        .unwrap();
    }
    rows
}

async fn number(pool: &PgPool, question: &'static str) -> i64 {
    sqlx::query_scalar(question).fetch_one(pool).await.unwrap()
}

/// What characters, sacks and orders to buy hold.
const GOLD: &str = "SELECT ((SELECT coalesce(sum(gold), 0) FROM characters)
    + (SELECT coalesce(sum(gold), 0) FROM sacks)
    + (SELECT coalesce(sum(locked_gold), 0) FROM market_orders))::bigint";

/// Fills the database of a version of the game, opens it as the server does
/// today, and looks for everything.
fn check(version: i64, families: &[Family]) {
    let database = Database::new();
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let old = old_items(families);
    let gold = runtime.block_on(async {
        let pool = PgPool::connect(&database.url()).await.unwrap();
        sqlx::migrate!().run_to(version, &pool).await.unwrap();
        for some in old.chunks(12) {
            database.execute(&some.iter().map(rows).collect::<String>());
        }
        // An order on something that stays in the game.
        database.execute(
            "INSERT INTO market_orders (id, market, owner, side, kind, price, quantity,
                     locked_gold, fee_rate, sold_value, fees_paid, created_at)
                 VALUES (1, 'market', 1, 'buy', 'wooden_sword', 5, 3, 15, 250, 0, 0, now())",
        );
        let gold = number(&pool, GOLD).await;
        pool.close().await;
        gold
    });

    runtime.block_on(async {
        // As the server does when it starts.
        let pool = open(&database.url()).await.unwrap();
        let world = load_world(&pool).await.unwrap();
        assert_eq!(number(&pool, GOLD).await, gold);

        for one in &old {
            let character = load(&pool, one.id).await.unwrap();
            // Only the locked Gold came back.
            let back = if one.leaves() { one.locked() } else { 0 };
            assert_eq!(character.gold.0, 1000 + back, "{}", one.kind);
            let mut kept: Vec<_> = character.inventory.items().collect();
            kept.sort_by_key(|(_, item)| item.serial);
            let expected = [
                (Place::Bag(0), one.item(BAG)),
                (Place::Equipped(one.slot()), one.item(WORN)),
                (Place::Vault(0), one.item(VAULT)),
            ];
            assert_eq!(kept, expected, "{}", one.kind);

            let sack = world
                .sacks
                .iter()
                .find(|sack| sack.id == Uuid::from_u128(u128::from(one.id)))
                .unwrap();
            assert_eq!(sack.fallen.gold, one.id);
            assert_eq!(sack.fallen.items, [one.item(SACK)], "{}", one.kind);

            let mut waiting: Vec<_> = world.exchange.stored(one.id, one.market).collect();
            waiting.sort_by_key(|item| item.serial);
            let mut expected = vec![one.item(PICK_UP)];
            if one.leaves() {
                expected.push(one.item(ON_SALE));
            }
            assert_eq!(waiting, expected, "{}", one.kind);

            let icons: (String, String) = sqlx::query_as(
                "SELECT icon, main_tab_icon FROM vault_tabs
                    JOIN characters ON characters.id = owner WHERE owner = $1",
            )
            .bind(one.id as i64)
            .fetch_one(&pool)
            .await
            .unwrap();
            let new = one.new.key().to_owned();
            assert_eq!(icons, (new.clone(), new), "{}", one.kind);
        }

        // One to buy and one to sell for each one that stays, and the sword.
        let orders = number(&pool, "SELECT count(*) FROM market_orders").await;
        let left = old.iter().filter(|one| !one.leaves()).count() as i64;
        assert_eq!(orders, left * 2 + 1);

        let spells = "SELECT count(*) FROM items WHERE spells <> '{}' OR rune_broken";
        assert_eq!(number(&pool, spells).await, 0);
        // History keeps the old names.
        let history: i64 = sqlx::query_scalar("SELECT count(*) FROM trades WHERE kind = $1")
            .bind(&old[0].kind)
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(history, 1);
        pool.close().await;
    });
}

#[test]
fn every_old_weapon_becomes_runic_wherever_it_is() {
    check(16, &WEAPONS);
}

#[test]
fn one_item_for_each_kind_takes_the_place_of_the_others() {
    check(19, &KINDS);
}
