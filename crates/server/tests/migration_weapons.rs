//! The old weapons of a database become runic ones and nothing is lost.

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

/// Old family, the runic one that takes its place, and the rune it gets.
const FAMILIES: [(&str, &str, &str); 36] = [
    ("sword", "runic_sabre", "fire_rune"),
    ("crescent_blade", "runic_sabre", "fire_rune"),
    ("lava_blade", "runic_sabre", "fire_rune"),
    ("log_axe", "runic_sabre", "fire_rune"),
    ("wheel_axe", "runic_sabre", "fire_rune"),
    ("stag_axe", "runic_sabre", "fire_rune"),
    ("dragon_spear", "runic_sabre", "fire_rune"),
    ("banner_spear", "runic_sabre", "fire_rune"),
    ("harpoon", "runic_sabre", "fire_rune"),
    ("fangs", "runic_sabre", "fire_rune"),
    ("thorn", "runic_sabre", "fire_rune"),
    ("shears", "runic_sabre", "fire_rune"),
    ("mace", "runic_flamberge", "stone_rune"),
    ("war_bell", "runic_flamberge", "stone_rune"),
    ("anvil", "runic_flamberge", "stone_rune"),
    ("bow", "runic_recurve", "fire_rune"),
    ("bone_bow", "runic_recurve", "fire_rune"),
    ("hunting_harp", "runic_recurve", "fire_rune"),
    ("crossbow", "runic_longbow", "fire_rune"),
    ("nailer", "runic_longbow", "fire_rune"),
    ("bellows", "runic_longbow", "fire_rune"),
    ("fire_staff", "runic_rod", "fire_rune"),
    ("brazier", "runic_rod", "fire_rune"),
    ("lava_lantern", "runic_rod", "fire_rune"),
    ("frost_staff", "runic_rod", "fire_rune"),
    ("icicle", "runic_rod", "fire_rune"),
    ("winter_mirror", "runic_rod", "fire_rune"),
    ("shadow_staff", "runic_rod", "fire_rune"),
    ("ash_book", "runic_rod", "fire_rune"),
    ("raven_perch", "runic_rod", "fire_rune"),
    ("holy_staff", "runic_crook", "holy_rune"),
    ("dawn_chime", "runic_crook", "holy_rune"),
    ("reliquary", "runic_crook", "holy_rune"),
    ("root_staff", "runic_crook", "holy_rune"),
    ("hive", "runic_crook", "holy_rune"),
    ("mushroom_staff", "runic_crook", "holy_rune"),
];

/// The places where each character keeps one old weapon.
const PLACES: usize = 6;
const BAG: usize = 0;
const HAND: usize = 1;
const VAULT: usize = 2;
const SACK: usize = 3;
const PICK_UP: usize = 4;
const ON_SALE: usize = 5;

struct Old {
    /// Number of the character that has it, and of its sack.
    id: u64,
    kind: String,
    new: ItemId,
    rune: Rune,
    market: MarketId,
}

impl Old {
    fn serial(&self, place: usize) -> u128 {
        u128::from(self.id) * PLACES as u128 + place as u128
    }

    /// What the item in this place must be after the change.
    fn item(&self, place: usize) -> Item {
        let mut item = Item::new(self.new);
        item.rune = Some(self.rune);
        item.rarity = Rarity::Good;
        item.durability = 1200;
        item.created_by = Signature::new("Ada");
        item.serial = Some(self.serial(place));
        item
    }

    /// Locked by its order to buy the old weapon.
    fn locked(&self) -> u64 {
        (10 + self.id) * 2
    }
}

/// One character for every old weapon of every tier.
fn old_weapons() -> Vec<Old> {
    let tiers = ["", "_2", "_3"];
    let all = FAMILIES
        .iter()
        .flat_map(|family| tiers.map(|tier| (family, tier)));
    all.zip(1..)
        .map(|((&(old, new, rune), tier), id)| Old {
            id,
            kind: format!("{old}{tier}"),
            new: ItemId::from_key(&format!("{new}{tier}")).expect("a runic weapon"),
            rune: ItemId::from_key(rune)
                .and_then(Rune::from_item)
                .expect("a rune"),
            market: MarketId::ALL[id as usize % MarketId::ALL.len()],
        })
        .collect()
}

/// The rows of the game before the change, with everything a character can do
/// with an old weapon.
fn rows(old: &Old) -> String {
    let Old { id, kind, .. } = old;
    let market = old.market.key();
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
            HAND,
            format!("{id}, NULL, NULL, 'weapon', NULL, NULL, NULL, NULL, NULL"),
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
                 VALUES ('{serial}', '{kind}', {columns}, '{{slash,whirlwind}}', 1, 'Ada',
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

#[test]
fn every_old_weapon_becomes_runic_wherever_it_is() {
    let database = Database::new();
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let old = old_weapons();
    let gold = runtime.block_on(async {
        let pool = PgPool::connect(&database.url()).await.unwrap();
        sqlx::migrate!().run_to(16, &pool).await.unwrap();
        for weapons in old.chunks(12) {
            database.execute(&weapons.iter().map(rows).collect::<String>());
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

        for weapon in &old {
            let character = load(&pool, weapon.id).await.unwrap();
            // Only the locked Gold came back.
            assert_eq!(character.gold.0, 1000 + weapon.locked(), "{}", weapon.kind);
            let mut kept: Vec<_> = character.inventory.items().collect();
            kept.sort_by_key(|(_, item)| item.serial);
            let expected = [
                (Place::Bag(0), weapon.item(BAG)),
                (Place::Equipped(Slot::Weapon), weapon.item(HAND)),
                (Place::Vault(0), weapon.item(VAULT)),
            ];
            assert_eq!(kept, expected, "{}", weapon.kind);

            let sack = world
                .sacks
                .iter()
                .find(|sack| sack.id == Uuid::from_u128(u128::from(weapon.id)))
                .unwrap();
            assert_eq!(sack.fallen.gold, weapon.id);
            assert_eq!(sack.fallen.items, [weapon.item(SACK)], "{}", weapon.kind);

            let mut waiting: Vec<_> = world.exchange.stored(weapon.id, weapon.market).collect();
            waiting.sort_by_key(|item| item.serial);
            let expected = [weapon.item(PICK_UP), weapon.item(ON_SALE)];
            assert_eq!(waiting, expected, "{}", weapon.kind);
        }

        let orders: Vec<_> = MarketId::ALL
            .into_iter()
            .flat_map(|market| world.exchange.book(market).iter())
            .map(|order| (order.kind, order.left))
            .collect();
        assert_eq!(orders, [(ItemId::WoodenSword, 3)]);

        let spells = "SELECT count(*) FROM items WHERE spells <> '{}' OR rune_broken";
        assert_eq!(number(&pool, spells).await, 0);
        let icons = "SELECT count(*) FROM characters JOIN vault_tabs ON owner = characters.id
            WHERE icon LIKE 'runic%' AND main_tab_icon = icon";
        assert_eq!(number(&pool, icons).await, old.len() as i64);
        // History keeps the old names.
        let history = "SELECT count(*) FROM trades WHERE kind = 'sword'";
        assert_eq!(number(&pool, history).await, 1);
        pool.close().await;
    });
}
