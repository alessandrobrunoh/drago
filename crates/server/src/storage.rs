//! What the database keeps, and the only task that changes characters in it.

use std::{sync::mpsc::Sender, time::Duration};

use bevy::{
    log::{error, warn},
    math::Vec2,
};
use drago_rules::{
    combat::spells::SpellId,
    config::STACK,
    items::{
        catalog::{ItemId, Rune, Slot},
        inventory::{Inventory, Item, Place, Signature},
    },
};
use sqlx::{
    PgConnection, PgPool, Row,
    postgres::{PgPoolOptions, PgRow},
};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};
use uuid::Uuid;

use crate::{people::Character, records::News};

/// Pause before trying again when the database does not answer.
const RETRY: Duration = Duration::from_secs(1);
/// Name of the only city, for what is in its vault.
const CITY: &str = "start";

/// Something to do in the database, in the order it was asked.
pub enum Work {
    Save(Box<Character>),
    Load(u64),
    /// Everything asked before this has been done.
    Finish(Sender<()>),
}

/// Connects and brings the tables to the current version.
pub async fn open(url: &str) -> Result<PgPool, sqlx::Error> {
    let pool = PgPoolOptions::new()
        .max_connections(8)
        .acquire_timeout(Duration::from_secs(5))
        .connect(url)
        .await?;
    sqlx::migrate!().run(&pool).await?;
    Ok(pool)
}

/// Does one thing at a time: a character is never read before its last save,
/// and an item that changes owner is never written by two saves at once.
pub async fn keep(pool: PgPool, mut work: UnboundedReceiver<Work>, news: UnboundedSender<News>) {
    while let Some(next) = work.recv().await {
        match next {
            Work::Save(character) => {
                while let Err(problem) = save(&pool, &character).await {
                    if !is_passing(&problem) {
                        error!("{} non è stato salvato: {problem}", character.name);
                        break;
                    }
                    warn!("il database non risponde, riprovo: {problem}");
                    tokio::time::sleep(RETRY).await;
                }
            }
            Work::Load(id) => {
                let character = load(&pool, id)
                    .await
                    .inspect_err(|problem| error!("il personaggio {id} non si legge: {problem}"))
                    .ok()
                    .map(Box::new);
                // Nobody listens only while the server is closing.
                let _ = news.send(News::Loaded { id, character });
            }
            Work::Finish(done) => {
                let _ = done.send(());
            }
        }
    }
}

/// Whether the same request can work later: the database is restarting or
/// cannot be reached. Any other problem would block the queue forever.
fn is_passing(problem: &sqlx::Error) -> bool {
    match problem {
        sqlx::Error::Io(_) | sqlx::Error::PoolTimedOut | sqlx::Error::WorkerCrashed => true,
        // Connection, resources, operator and system errors, and conflicts.
        sqlx::Error::Database(problem) => problem.code().is_some_and(|code| {
            ["08", "40", "53", "57", "58"]
                .iter()
                .any(|class| code.starts_with(class))
        }),
        _ => false,
    }
}

/// Character and fingerprint of the password of an account.
pub async fn find_account(pool: &PgPool, name: &str) -> Result<Option<(u64, String)>, sqlx::Error> {
    sqlx::query(
        "SELECT characters.id, accounts.password
         FROM accounts JOIN characters ON characters.account = accounts.id
         WHERE lower(accounts.name) = lower($1)",
    )
    .bind(name)
    .fetch_optional(pool)
    .await?
    .map(|row| Ok((row.try_get::<i64, _>(0)? as u64, row.try_get(1)?)))
    .transpose()
}

/// Creates an account with its character, and returns the character.
pub async fn create_account(
    pool: &PgPool,
    name: &str,
    fingerprint: &str,
) -> Result<u64, sqlx::Error> {
    let mut change = pool.begin().await?;
    let id: i64 = sqlx::query_scalar(
        "WITH account AS (
             INSERT INTO accounts (name, password) VALUES ($1, $2) RETURNING id
         )
         INSERT INTO characters (account, name) SELECT id, $1 FROM account RETURNING id",
    )
    .bind(name)
    .bind(fingerprint)
    .fetch_one(&mut *change)
    .await?;
    let mut inventory = Inventory::default();
    number_items(&mut inventory);
    write_items(&mut change, id, &inventory).await?;
    change.commit().await?;
    Ok(id as u64)
}

/// Gives a number to the items that have never been saved. Returns false when
/// all of them already had one.
pub fn number_items(inventory: &mut Inventory) -> bool {
    let mut is_changed = false;
    for item in inventory.items_mut().filter(|item| item.serial.is_none()) {
        item.serial = Some(Uuid::new_v4().as_u128());
        is_changed = true;
    }
    is_changed
}

pub async fn save(pool: &PgPool, character: &Character) -> Result<(), sqlx::Error> {
    let id = character.id as i64;
    let mut change = pool.begin().await?;
    sqlx::query(
        "UPDATE characters SET x = $2, y = $3, health = $4, saved_at = now() WHERE id = $1",
    )
    .bind(id)
    .bind(character.position.map(|position| position.x))
    .bind(character.position.map(|position| position.y))
    .bind(character.health)
    .execute(&mut *change)
    .await?;
    write_items(&mut change, id, &character.inventory).await?;
    change.commit().await
}

/// Makes the rows equal to the inventory, and writes down what changed owner.
async fn write_items(
    change: &mut PgConnection,
    owner: i64,
    inventory: &Inventory,
) -> Result<(), sqlx::Error> {
    let mut ids = Vec::new();
    let mut kinds = Vec::new();
    let mut bags = Vec::new();
    let mut worn = Vec::new();
    let mut vaults = Vec::new();
    let mut spells = Vec::new();
    let mut quantities = Vec::new();
    let mut signatures = Vec::new();
    let mut runes = Vec::new();
    for (place, item) in inventory.items() {
        let serial = item
            .serial
            .ok_or_else(|| sqlx::Error::InvalidArgument("an item without number".to_owned()))?;
        let (bag, slot, vault) = match place {
            Place::Bag(index) => (Some(index as i16), None, None),
            Place::Equipped(slot) => (None, Some(slot.key()), None),
            Place::Vault(index) => (None, None, Some(index as i16)),
            Place::Chest(_) => unreachable!("a player does not own the chest"),
        };
        ids.push(Uuid::from_u128(serial));
        kinds.push(item.id.key());
        bags.push(bag);
        worn.push(slot);
        vaults.push(vault);
        // One text for each item: `unnest` would mix lists inside a list.
        let keys: Vec<&str> = item.spells().map(|spell| spell.key()).collect();
        spells.push(keys.join(","));
        quantities.push(i16::from(item.count));
        let signature = item.created_by.as_ref();
        signatures.push(signature.map(|signature| signature.name().to_owned()));
        runes.push(item.rune.map(|rune| rune.item().key()));
    }

    // Before the rows change: who had what.
    sqlx::query(
        "INSERT INTO item_log (item, kind, character, is_gain)
         SELECT id, kind, owner, false FROM items WHERE owner = $1 AND id <> ALL($2)
         UNION ALL
         SELECT new.id, new.kind, $1, true FROM unnest($2, $3) AS new (id, kind)
         WHERE NOT EXISTS (SELECT FROM items WHERE items.id = new.id AND owner = $1)",
    )
    .bind(owner)
    .bind(&ids)
    .bind(&kinds)
    .execute(&mut *change)
    .await?;
    sqlx::query("DELETE FROM items WHERE owner = $1 AND id <> ALL($2)")
        .bind(owner)
        .bind(&ids)
        .execute(&mut *change)
        .await?;
    // Who crafted an item is written once: no owner can change it.
    sqlx::query(
        "INSERT INTO items
             (id, owner, kind, bag, worn, vault, vault_city, spells, quantity, created_by, rune)
         SELECT id, $1, kind, bag, worn, vault, CASE WHEN vault IS NOT NULL THEN $10 END,
             string_to_array(spells, ','), quantity, created_by, rune
         FROM unnest($2, $3, $4, $5, $6, $7, $8, $9, $11)
             AS new (id, kind, bag, worn, vault, spells, quantity, created_by, rune)
         ON CONFLICT (id) DO UPDATE SET
             owner = excluded.owner,
             bag = excluded.bag,
             worn = excluded.worn,
             vault = excluded.vault,
             vault_city = excluded.vault_city,
             spells = excluded.spells,
             quantity = excluded.quantity,
             rune = excluded.rune",
    )
    .bind(owner)
    .bind(&ids)
    .bind(&kinds)
    .bind(&bags)
    .bind(&worn)
    .bind(&vaults)
    .bind(&spells)
    .bind(&quantities)
    .bind(&signatures)
    .bind(CITY)
    .bind(&runes)
    .execute(&mut *change)
    .await?;
    Ok(())
}

pub async fn load(pool: &PgPool, id: u64) -> Result<Character, sqlx::Error> {
    let row = sqlx::query("SELECT name, x, y, health FROM characters WHERE id = $1")
        .bind(id as i64)
        .fetch_one(pool)
        .await?;
    let position: (Option<f32>, Option<f32>) = (row.try_get("x")?, row.try_get("y")?);
    let mut inventory = Inventory::empty();
    let rows = sqlx::query(
        "SELECT id, kind, bag, worn, vault, vault_city, spells, quantity, created_by, rune
         FROM items WHERE owner = $1",
    )
    .bind(id as i64)
    .fetch_all(pool)
    .await?;
    for row in &rows {
        // An item that is not understood stops the login: entering without it
        // would delete it at the next save.
        let (place, item) = read_item(row)?;
        if !inventory.put(place, item) {
            return Err(unknown("item place", format!("{place:?}")));
        }
    }
    Ok(Character {
        id,
        name: row.try_get("name")?,
        position: position.0.zip(position.1).map(Vec2::from),
        health: row.try_get("health")?,
        inventory,
    })
}

fn read_item(row: &PgRow) -> Result<(Place, Item), sqlx::Error> {
    let kind: String = row.try_get("kind")?;
    let bag: Option<i16> = row.try_get("bag")?;
    let worn: Option<String> = row.try_get("worn")?;
    let vault: Option<i16> = row.try_get("vault")?;
    let city: Option<String> = row.try_get("vault_city")?;
    let spells: Vec<String> = row.try_get("spells")?;
    let quantity: i16 = row.try_get("quantity")?;
    let created_by: Option<String> = row.try_get("created_by")?;
    let rune_key: Option<String> = row.try_get("rune")?;
    if let Some(city) = city.filter(|city| city != CITY) {
        return Err(unknown("city", city));
    }
    let place = match (bag, vault, worn) {
        (Some(index), ..) => Place::Bag(index as usize),
        (None, Some(index), _) => Place::Vault(index as usize),
        (None, None, worn) => {
            let worn = worn.unwrap_or_default();
            Place::Equipped(Slot::from_key(&worn).ok_or_else(|| unknown("slot", worn))?)
        }
    };
    let id = ItemId::from_key(&kind).ok_or_else(|| unknown("item", kind))?;
    let mut item = Item::new(id);
    item.rune = rune_key
        .and_then(|key| ItemId::from_key(&key))
        .and_then(Rune::from_item)
        .filter(|_| id.is_runic());
    let most = if id.def().stacks() { STACK } else { 1 };
    item.count = u8::try_from(quantity)
        .ok()
        .filter(|count| (1..=most).contains(count))
        .ok_or_else(|| unknown("quantity", format!("{quantity} of {}", id.key())))?;
    // An empty name is a signature too, but a missing one is not.
    item.created_by = created_by
        .map(|name| Signature::new(&name).ok_or_else(|| unknown("signature", name)))
        .transpose()?;
    // A spell that the item no longer has leaves the first of its group.
    for spell in spells.iter().filter_map(|key| SpellId::from_key(key)) {
        item.choose(spell);
    }
    item.serial = Some(row.try_get::<Uuid, _>("id")?.as_u128());
    Ok((place, item))
}

fn unknown(what: &str, value: String) -> sqlx::Error {
    sqlx::Error::Decode(format!("unknown {what}: {value}").into())
}
