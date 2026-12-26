//! What the database keeps, and the only task that changes characters in it.

use std::{sync::mpsc::Sender, time::Duration};

use bevy::{
    log::{error, warn},
    math::Vec2,
};
use drago_rules::{
    combat::spells::SpellId,
    config::{STACK, START_GOLD},
    gold::{Gold, GoldReason, Ledger},
    items::{
        catalog::{ItemId, Slot},
        inventory::{Inventory, Item, Place, Signature},
        sack::Fallen,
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
    Save(Box<Changes>),
    Load(u64),
    /// Everything asked before this has been done. The answer says whether every
    /// save was accepted.
    Finish(Sender<bool>),
}

/// Everything that changed in a step. It is written whole or not at all, so what
/// is in the database is always the exact copy of a moment of the game: an item
/// that changes hands is never there twice, and never missing.
#[derive(Clone, Debug, Default)]
pub struct Changes {
    pub characters: Vec<Character>,
    /// New ones, and those that lost something.
    pub sacks: Vec<SavedSack>,
    /// Sacks that are not there any more.
    pub gone: Vec<Uuid>,
    /// Seconds left of the sacks that did not change.
    pub clocks: Vec<(Uuid, f32)>,
    /// Totals, not differences: writing them twice changes nothing.
    pub ledger: Option<Ledger>,
}

impl Changes {
    pub fn is_empty(&self) -> bool {
        self.characters.is_empty()
            && self.sacks.is_empty()
            && self.gone.is_empty()
            && self.clocks.is_empty()
            && self.ledger.is_none()
    }
}

impl From<Character> for Changes {
    fn from(character: Character) -> Self {
        Self {
            characters: vec![character],
            ..Self::default()
        }
    }
}

/// A sack on the ground, and the seconds it has left.
#[derive(Clone, Debug, PartialEq)]
pub struct SavedSack {
    pub id: Uuid,
    pub left: f32,
    pub fallen: Fallen,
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
///
/// After a refused save nothing else is written: what comes later is made on top
/// of it, and would leave a moment that never existed. The game must stop.
pub async fn keep(pool: PgPool, mut work: UnboundedReceiver<Work>, news: UnboundedSender<News>) {
    let mut is_refused = false;
    while let Some(next) = work.recv().await {
        match next {
            Work::Save(_) if is_refused => {}
            Work::Save(changes) => {
                while let Err(problem) = write(&pool, &changes).await {
                    if !is_passing(&problem) {
                        error!("il database ha rifiutato un salvataggio: {problem}");
                        is_refused = true;
                        let _ = news.send(News::Refused);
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
                let _ = done.send(!is_refused);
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
         INSERT INTO characters (account, name, gold) SELECT id, $1, $3 FROM account RETURNING id",
    )
    .bind(name)
    .bind(fingerprint)
    .bind(amount(START_GOLD))
    .fetch_one(&mut *change)
    .await?;
    // The only total that the game does not write.
    sqlx::query(
        "INSERT INTO gold_totals (reason, amount) VALUES ($1, $2)
         ON CONFLICT (reason) DO UPDATE SET amount = gold_totals.amount + excluded.amount",
    )
    .bind(GoldReason::Start.key())
    .bind(amount(START_GOLD))
    .execute(&mut *change)
    .await?;
    let mut inventory = Inventory::default();
    number_items(&mut inventory);
    let mut rows = Rows::default();
    rows.add_inventory(id, &inventory)?;
    write_items(&mut change, &[id], &[], &rows).await?;
    change.commit().await?;
    Ok(id as u64)
}

/// Gives a number to the items that have never been saved. Returns false when
/// all of them already had one.
pub fn number_items(inventory: &mut Inventory) -> bool {
    number(inventory.items_mut())
}

pub(crate) fn number<'a>(items: impl Iterator<Item = &'a mut Item>) -> bool {
    let mut is_changed = false;
    for item in items.filter(|item| item.serial.is_none()) {
        item.serial = Some(Uuid::new_v4().as_u128());
        is_changed = true;
    }
    is_changed
}

/// Gold as the database keeps it. Nobody can have more than this.
fn amount(gold: u64) -> i64 {
    i64::try_from(gold).unwrap_or(i64::MAX)
}

pub async fn write(pool: &PgPool, changes: &Changes) -> Result<(), sqlx::Error> {
    let mut change = pool.begin().await?;
    write_sacks(&mut change, changes).await?;
    write_characters(&mut change, &changes.characters).await?;

    let mut rows = Rows::default();
    for character in &changes.characters {
        rows.add_inventory(character.id as i64, &character.inventory)?;
    }
    for sack in &changes.sacks {
        for item in &sack.fallen.items {
            rows.add(Holder::Sack(sack.id), item)?;
        }
    }
    let owners: Vec<i64> = changes.characters.iter().map(|it| it.id as i64).collect();
    let written = changes.sacks.iter().map(|sack| sack.id);
    let sacks: Vec<Uuid> = written.chain(changes.gone.iter().copied()).collect();
    write_items(&mut change, &owners, &sacks, &rows).await?;

    // Now they are empty: what somebody took has another holder.
    if !changes.gone.is_empty() {
        sqlx::query("DELETE FROM sacks WHERE id = ANY($1)")
            .bind(&changes.gone)
            .execute(&mut *change)
            .await?;
    }
    if let Some(ledger) = &changes.ledger {
        write_totals(&mut change, ledger).await?;
    }
    change.commit().await
}

async fn write_characters(
    change: &mut PgConnection,
    characters: &[Character],
) -> Result<(), sqlx::Error> {
    if characters.is_empty() {
        return Ok(());
    }
    let ids: Vec<i64> = characters.iter().map(|it| it.id as i64).collect();
    let xs: Vec<Option<f32>> = characters.iter().map(|it| Some(it.position?.x)).collect();
    let ys: Vec<Option<f32>> = characters.iter().map(|it| Some(it.position?.y)).collect();
    let healths: Vec<Option<f32>> = characters.iter().map(|it| it.health).collect();
    let gold: Vec<i64> = characters.iter().map(|it| amount(it.gold.0)).collect();
    sqlx::query(
        "UPDATE characters
         SET x = new.x, y = new.y, health = new.health, gold = new.gold, saved_at = now()
         FROM unnest($1, $2, $3, $4, $5) AS new (id, x, y, health, gold)
         WHERE characters.id = new.id",
    )
    .bind(&ids)
    .bind(&xs)
    .bind(&ys)
    .bind(&healths)
    .bind(&gold)
    .execute(change)
    .await?;
    Ok(())
}

async fn write_sacks(change: &mut PgConnection, changes: &Changes) -> Result<(), sqlx::Error> {
    let sacks = &changes.sacks;
    if !sacks.is_empty() {
        let ids: Vec<Uuid> = sacks.iter().map(|sack| sack.id).collect();
        let names: Vec<&str> = sacks.iter().map(|sack| sack.fallen.name.as_str()).collect();
        let xs: Vec<f32> = sacks.iter().map(|sack| sack.fallen.position.x).collect();
        let ys: Vec<f32> = sacks.iter().map(|sack| sack.fallen.position.y).collect();
        let gold: Vec<i64> = sacks.iter().map(|sack| amount(sack.fallen.gold)).collect();
        let left: Vec<f32> = sacks.iter().map(|sack| sack.left).collect();
        sqlx::query(
            "INSERT INTO sacks (id, name, x, y, gold, seconds)
             SELECT id, name, x, y, gold, seconds
             FROM unnest($1, $2, $3, $4, $5, $6) AS new (id, name, x, y, gold, seconds)
             ON CONFLICT (id) DO UPDATE SET gold = excluded.gold, seconds = excluded.seconds",
        )
        .bind(&ids)
        .bind(&names)
        .bind(&xs)
        .bind(&ys)
        .bind(&gold)
        .bind(&left)
        .execute(&mut *change)
        .await?;
    }
    if !changes.clocks.is_empty() {
        let (ids, left): (Vec<Uuid>, Vec<f32>) = changes.clocks.iter().copied().unzip();
        sqlx::query(
            "UPDATE sacks SET seconds = new.seconds
             FROM unnest($1, $2) AS new (id, seconds) WHERE sacks.id = new.id",
        )
        .bind(&ids)
        .bind(&left)
        .execute(&mut *change)
        .await?;
    }
    Ok(())
}

async fn write_totals(change: &mut PgConnection, ledger: &Ledger) -> Result<(), sqlx::Error> {
    // New characters may have been created since the game read this one.
    let ours = GoldReason::ALL
        .into_iter()
        .filter(|reason| *reason != GoldReason::Start);
    let (reasons, amounts): (Vec<&str>, Vec<i64>) = ours
        .map(|reason| (reason.key(), amount(ledger.total(reason))))
        .unzip();
    sqlx::query(
        "INSERT INTO gold_totals (reason, amount)
         SELECT reason, amount FROM unnest($1, $2) AS new (reason, amount)
         ON CONFLICT (reason) DO UPDATE SET amount = excluded.amount",
    )
    .bind(&reasons)
    .bind(&amounts)
    .execute(change)
    .await?;
    Ok(())
}

/// Where an item is.
#[derive(Clone, Copy)]
enum Holder {
    Character(i64, Place),
    Sack(Uuid),
}

/// Rows of the items, a list for each column: the way `unnest` takes them.
#[derive(Default)]
struct Rows {
    ids: Vec<Uuid>,
    owners: Vec<Option<i64>>,
    sacks: Vec<Option<Uuid>>,
    kinds: Vec<&'static str>,
    bags: Vec<Option<i16>>,
    worn: Vec<Option<&'static str>>,
    vaults: Vec<Option<i16>>,
    spells: Vec<String>,
    quantities: Vec<i16>,
    signatures: Vec<Option<String>>,
}

impl Rows {
    fn add_inventory(&mut self, owner: i64, inventory: &Inventory) -> Result<(), sqlx::Error> {
        for (place, item) in inventory.items() {
            self.add(Holder::Character(owner, place), &item)?;
        }
        Ok(())
    }

    fn add(&mut self, holder: Holder, item: &Item) -> Result<(), sqlx::Error> {
        let serial = item
            .serial
            .ok_or_else(|| sqlx::Error::InvalidArgument("an item without number".to_owned()))?;
        let (owner, sack, place) = match holder {
            Holder::Character(owner, place) => (Some(owner), None, Some(place)),
            Holder::Sack(sack) => (None, Some(sack), None),
        };
        let (bag, slot, vault) = match place {
            Some(Place::Bag(index)) => (Some(index as i16), None, None),
            Some(Place::Equipped(slot)) => (None, Some(slot.key()), None),
            Some(Place::Vault(index)) => (None, None, Some(index as i16)),
            Some(Place::Chest(_)) => unreachable!("a player does not own the chest"),
            None => (None, None, None),
        };
        self.ids.push(Uuid::from_u128(serial));
        self.owners.push(owner);
        self.sacks.push(sack);
        self.kinds.push(item.id.key());
        self.bags.push(bag);
        self.worn.push(slot);
        self.vaults.push(vault);
        // One text for each item: `unnest` would mix lists inside a list.
        let keys: Vec<&str> = item.spells().map(|spell| spell.key()).collect();
        self.spells.push(keys.join(","));
        self.quantities.push(i16::from(item.count));
        let signature = item.created_by.as_ref();
        self.signatures
            .push(signature.map(|signature| signature.name().to_owned()));
        Ok(())
    }
}

/// These characters and sacks have exactly these items from now on. Writes down
/// what the characters got and lost. An item that changes holder keeps its row.
async fn write_items(
    change: &mut PgConnection,
    owners: &[i64],
    sacks: &[Uuid],
    rows: &Rows,
) -> Result<(), sqlx::Error> {
    if owners.is_empty() && sacks.is_empty() {
        return Ok(());
    }
    // Before the rows change: who had what.
    sqlx::query(
        "WITH new AS (
             SELECT id, kind, owner FROM unnest($2, $3, $4) AS new (id, kind, owner)
         )
         INSERT INTO item_log (item, kind, character, is_gain)
         SELECT id, kind, owner, false FROM items
         WHERE owner = ANY($1) AND NOT EXISTS (
             SELECT FROM new WHERE new.id = items.id AND new.owner = items.owner
         )
         UNION ALL
         SELECT id, kind, owner, true FROM new
         WHERE owner IS NOT NULL AND NOT EXISTS (
             SELECT FROM items WHERE items.id = new.id AND items.owner = new.owner
         )",
    )
    .bind(owners)
    .bind(&rows.ids)
    .bind(&rows.kinds)
    .bind(&rows.owners)
    .execute(&mut *change)
    .await?;
    sqlx::query(
        "DELETE FROM items
         WHERE (owner = ANY($1) OR sack = ANY($2))
             AND NOT EXISTS (SELECT FROM unnest($3) AS new (id) WHERE new.id = items.id)",
    )
    .bind(owners)
    .bind(sacks)
    .bind(&rows.ids)
    .execute(&mut *change)
    .await?;
    // Who crafted an item is written once: no owner can change it.
    sqlx::query(
        "INSERT INTO items
             (id, owner, sack, kind, bag, worn, vault, vault_city, spells, quantity, created_by)
         SELECT id, owner, sack, kind, bag, worn, vault,
             CASE WHEN vault IS NOT NULL THEN $11 END,
             string_to_array(spells, ','), quantity, created_by
         FROM unnest($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
             AS new (id, owner, sack, kind, bag, worn, vault, spells, quantity, created_by)
         ON CONFLICT (id) DO UPDATE SET
             owner = excluded.owner,
             sack = excluded.sack,
             bag = excluded.bag,
             worn = excluded.worn,
             vault = excluded.vault,
             vault_city = excluded.vault_city,
             spells = excluded.spells,
             quantity = excluded.quantity",
    )
    .bind(&rows.ids)
    .bind(&rows.owners)
    .bind(&rows.sacks)
    .bind(&rows.kinds)
    .bind(&rows.bags)
    .bind(&rows.worn)
    .bind(&rows.vaults)
    .bind(&rows.spells)
    .bind(&rows.quantities)
    .bind(&rows.signatures)
    .bind(CITY)
    .execute(&mut *change)
    .await?;
    Ok(())
}

/// What the world needs before anybody enters.
pub struct Saved {
    pub sacks: Vec<SavedSack>,
    pub ledger: Ledger,
}

pub async fn load_world(pool: &PgPool) -> Result<Saved, sqlx::Error> {
    let mut sacks = Vec::new();
    let rows = sqlx::query("SELECT id, name, x, y, gold, seconds FROM sacks ORDER BY id")
        .fetch_all(pool)
        .await?;
    for row in &rows {
        let id: Uuid = row.try_get("id")?;
        let items = sqlx::query(
            "SELECT id, kind, spells, quantity, created_by
             FROM items WHERE sack = $1 ORDER BY kind, id",
        )
        .bind(id)
        .fetch_all(pool)
        .await?;
        sacks.push(SavedSack {
            id,
            left: row.try_get("seconds")?,
            fallen: Fallen {
                name: row.try_get("name")?,
                position: Vec2::new(row.try_get("x")?, row.try_get("y")?),
                gold: read_gold(row)?,
                items: items.iter().map(read_item).collect::<Result<_, _>>()?,
            },
        });
    }
    let mut ledger = Ledger::default();
    let rows = sqlx::query("SELECT reason, amount FROM gold_totals")
        .fetch_all(pool)
        .await?;
    for row in &rows {
        let reason: String = row.try_get("reason")?;
        let amount: i64 = row.try_get("amount")?;
        let reason = GoldReason::from_key(&reason).ok_or_else(|| unknown("reason", reason))?;
        ledger.count(reason, amount as u64);
    }
    Ok(Saved { sacks, ledger })
}

/// The table refuses negative amounts.
fn read_gold(row: &PgRow) -> Result<u64, sqlx::Error> {
    Ok(row.try_get::<i64, _>("gold")? as u64)
}

pub async fn load(pool: &PgPool, id: u64) -> Result<Character, sqlx::Error> {
    let row = sqlx::query("SELECT name, x, y, health, gold FROM characters WHERE id = $1")
        .bind(id as i64)
        .fetch_one(pool)
        .await?;
    let position: (Option<f32>, Option<f32>) = (row.try_get("x")?, row.try_get("y")?);
    let mut inventory = Inventory::empty();
    let rows = sqlx::query(
        "SELECT id, kind, bag, worn, vault, vault_city, spells, quantity, created_by
         FROM items WHERE owner = $1",
    )
    .bind(id as i64)
    .fetch_all(pool)
    .await?;
    for row in &rows {
        // An item that is not understood stops the login: entering without it
        // would delete it at the next save.
        let (place, item) = (read_place(row)?, read_item(row)?);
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
        gold: Gold(read_gold(&row)?),
    })
}

fn read_place(row: &PgRow) -> Result<Place, sqlx::Error> {
    let bag: Option<i16> = row.try_get("bag")?;
    let worn: Option<String> = row.try_get("worn")?;
    let vault: Option<i16> = row.try_get("vault")?;
    let city: Option<String> = row.try_get("vault_city")?;
    if let Some(city) = city.filter(|city| city != CITY) {
        return Err(unknown("city", city));
    }
    Ok(match (bag, vault, worn) {
        (Some(index), ..) => Place::Bag(index as usize),
        (None, Some(index), _) => Place::Vault(index as usize),
        (None, None, worn) => {
            let worn = worn.unwrap_or_default();
            Place::Equipped(Slot::from_key(&worn).ok_or_else(|| unknown("slot", worn))?)
        }
    })
}

pub(crate) fn read_item(row: &PgRow) -> Result<Item, sqlx::Error> {
    let kind: String = row.try_get("kind")?;
    let spells: Vec<String> = row.try_get("spells")?;
    let quantity: i16 = row.try_get("quantity")?;
    let created_by: Option<String> = row.try_get("created_by")?;
    let id = ItemId::from_key(&kind).ok_or_else(|| unknown("item", kind))?;
    let mut item = Item::new(id);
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
    Ok(item)
}

fn unknown(what: &str, value: String) -> sqlx::Error {
    sqlx::Error::Decode(format!("unknown {what}: {value}").into())
}
