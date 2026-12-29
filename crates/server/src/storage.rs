//! What the database keeps, and the only task that changes characters in it.

use std::{collections::HashMap, sync::mpsc::Sender, time::Duration};

use bevy::{
    log::{error, warn},
    math::Vec2,
};
use drago_rules::{
    combat::spells::{SpellId, StatusId},
    config::{STACK, START_GOLD},
    fame::Fame,
    gold::{Gold, GoldReason, Ledger},
    items::{
        catalog::{ItemId, MarketId, Rune, Slot},
        inventory::{Inventory, Item, Place, Signature},
        rarity::Rarity,
        sack::Fallen,
    },
    market::{
        book::{MarketOrder, OrderId, Side},
        fees::{Rate, Tab},
        trade::{Exchange, MarketChanges, Stored},
    },
    siege::{Guild, GuildId, GuildRank, Guilds, SavedTerritory, Territory},
    world::territory::SLOTS,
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
/// Name of the only territory that guilds fight for. It must never change.
const TERRITORY: &str = "first";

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
#[derive(Clone, Debug)]
pub struct Changes {
    /// Different every time: see [`is_repeated`].
    pub id: Uuid,
    pub characters: Vec<Character>,
    /// New ones, and those that lost something.
    pub sacks: Vec<SavedSack>,
    /// Sacks that are not there any more.
    pub gone: Vec<Uuid>,
    /// Seconds left of the sacks that did not change.
    pub clocks: Vec<(Uuid, f32)>,
    /// Totals, not differences: writing them twice changes nothing.
    pub ledger: Option<Ledger>,
    pub market: MarketChanges,
    /// The whole territory, in the same piece as the inventories: who conquers
    /// it loses a banner.
    pub territory: Option<SavedTerritory>,
    /// All the memberships: who is not here belongs to no guild.
    pub guilds: Option<Guilds>,
}

impl Default for Changes {
    fn default() -> Self {
        Self {
            id: Uuid::new_v4(),
            characters: Vec::new(),
            sacks: Vec::new(),
            gone: Vec::new(),
            clocks: Vec::new(),
            ledger: None,
            market: MarketChanges::default(),
            territory: None,
            guilds: None,
        }
    }
}

impl Changes {
    pub fn is_empty(&self) -> bool {
        self.characters.is_empty()
            && self.sacks.is_empty()
            && self.gone.is_empty()
            && self.clocks.is_empty()
            && self.ledger.is_none()
            && self.market.is_empty()
            && self.territory.is_none()
            && self.guilds.is_none()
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
    let emptied = Emptied {
        owners: vec![id],
        ..Emptied::default()
    };
    write_items(&mut change, &emptied, &rows).await?;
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
    let market = &changes.market;
    let mut change = pool.begin().await?;
    if is_repeated(&mut change, changes).await? {
        return Ok(());
    }
    write_sacks(&mut change, changes).await?;
    write_characters(&mut change, &changes.characters).await?;
    write_orders(&mut change, &market.orders).await?;

    let mut rows = Rows::default();
    for character in &changes.characters {
        rows.add_inventory(character.id as i64, &character.inventory)?;
    }
    for sack in &changes.sacks {
        for item in &sack.fallen.items {
            rows.add(Holder::Sack(sack.id), item)?;
        }
    }
    for order in &market.orders {
        for item in &order.items {
            rows.add(Holder::Order(number_of(order.id)), item)?;
        }
    }
    for (person, stored) in &market.stored {
        for kept in stored {
            let holder = Holder::Collector(*person as i64, kept.market);
            rows.add(holder, &kept.item)?;
        }
    }
    let closed: Vec<i64> = market.closed.iter().copied().map(number_of).collect();
    let sacks = changes.sacks.iter().map(|sack| sack.id);
    let orders = market.orders.iter().map(|order| number_of(order.id));
    let emptied = Emptied {
        owners: changes.characters.iter().map(|it| it.id as i64).collect(),
        sacks: sacks.chain(changes.gone.iter().copied()).collect(),
        orders: orders.chain(closed.iter().copied()).collect(),
        collectors: market.stored.iter().map(|(id, _)| *id as i64).collect(),
    };
    write_items(&mut change, &emptied, &rows).await?;

    // Now they are empty: what somebody took has another holder.
    if !changes.gone.is_empty() {
        sqlx::query("DELETE FROM sacks WHERE id = ANY($1)")
            .bind(&changes.gone)
            .execute(&mut *change)
            .await?;
    }
    if !closed.is_empty() {
        sqlx::query("DELETE FROM market_orders WHERE id = ANY($1)")
            .bind(&closed)
            .execute(&mut *change)
            .await?;
    }
    write_sales(&mut change, market).await?;
    if let Some(ledger) = &changes.ledger {
        write_totals(&mut change, ledger).await?;
    }
    if let Some(territory) = &changes.territory {
        write_territory(&mut change, territory).await?;
    }
    if let Some(guilds) = &changes.guilds {
        write_guilds(&mut change, guilds).await?;
    }
    change.commit().await
}

/// Whether these changes are already there. The connection can break right after
/// a save, before its answer: most of it can be written twice without harm, but
/// what is added to something else cannot.
async fn is_repeated(change: &mut PgConnection, changes: &Changes) -> Result<bool, sqlx::Error> {
    if changes.market.credits.is_empty() && changes.market.trades.is_empty() {
        return Ok(false);
    }
    let marked = sqlx::query("UPDATE last_addition SET id = $1 WHERE id <> $1")
        .bind(changes.id)
        .execute(change)
        .await?;
    Ok(marked.rows_affected() == 0)
}

fn number_of(order: OrderId) -> i64 {
    order.0 as i64
}

async fn write_orders(
    change: &mut PgConnection,
    orders: &[MarketOrder],
) -> Result<(), sqlx::Error> {
    if orders.is_empty() {
        return Ok(());
    }
    let ids: Vec<i64> = orders.iter().map(|it| number_of(it.id)).collect();
    let markets: Vec<&str> = orders.iter().map(|it| it.market.key()).collect();
    let owners: Vec<i64> = orders.iter().map(|it| it.owner as i64).collect();
    let sides: Vec<&str> = orders.iter().map(|it| it.side.key()).collect();
    let kinds: Vec<&str> = orders.iter().map(|it| it.kind.key()).collect();
    let prices: Vec<i32> = orders.iter().map(|it| it.price as i32).collect();
    let quantities: Vec<i32> = orders.iter().map(|it| it.left.into()).collect();
    let locked: Vec<i64> = orders.iter().map(|it| amount(it.locked_gold())).collect();
    let rates: Vec<i32> = orders.iter().map(|it| it.tab.rate.0 as i32).collect();
    let sold: Vec<i64> = orders.iter().map(|it| amount(it.tab.sold)).collect();
    let paid: Vec<i64> = orders.iter().map(|it| amount(it.tab.paid)).collect();
    let created: Vec<i64> = orders.iter().map(|it| it.created_at as i64).collect();
    // The rest of an order never changes.
    sqlx::query(
        "INSERT INTO market_orders
             (id, market, owner, side, kind, price, quantity, locked_gold, fee_rate, sold_value,
              fees_paid, created_at)
         SELECT id, market, owner, side, kind, price, quantity, locked_gold, fee_rate, sold_value,
             fees_paid, to_timestamp(created_at)
         FROM unnest($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
             AS new (id, market, owner, side, kind, price, quantity, locked_gold, fee_rate,
                 sold_value, fees_paid, created_at)
         ON CONFLICT (id) DO UPDATE SET
             quantity = excluded.quantity,
             locked_gold = excluded.locked_gold,
             sold_value = excluded.sold_value,
             fees_paid = excluded.fees_paid",
    )
    .bind(&ids)
    .bind(&markets)
    .bind(&owners)
    .bind(&sides)
    .bind(&kinds)
    .bind(&prices)
    .bind(&quantities)
    .bind(&locked)
    .bind(&rates)
    .bind(&sold)
    .bind(&paid)
    .bind(&created)
    .execute(change)
    .await?;
    Ok(())
}

/// Writes down the sales, and pays who is not in the world.
async fn write_sales(change: &mut PgConnection, market: &MarketChanges) -> Result<(), sqlx::Error> {
    if !market.credits.is_empty() {
        let (ids, gold): (Vec<i64>, Vec<i64>) = market
            .credits
            .iter()
            .map(|(id, gold)| (*id as i64, amount(*gold)))
            .unzip();
        // Added to what is there: nobody has a copy of these characters.
        sqlx::query(
            "UPDATE characters SET gold = characters.gold + new.gold
             FROM unnest($1, $2) AS new (id, gold) WHERE characters.id = new.id",
        )
        .bind(&ids)
        .bind(&gold)
        .execute(&mut *change)
        .await?;
    }
    let trades = &market.trades;
    if !trades.is_empty() {
        let markets: Vec<&str> = trades.iter().map(|it| it.market.key()).collect();
        let kinds: Vec<&str> = trades.iter().map(|it| it.kind.key()).collect();
        let quantities: Vec<i32> = trades.iter().map(|it| it.count.into()).collect();
        let prices: Vec<i32> = trades.iter().map(|it| it.price as i32).collect();
        let buyers: Vec<i64> = trades.iter().map(|it| it.buyer as i64).collect();
        let sellers: Vec<i64> = trades.iter().map(|it| it.seller as i64).collect();
        let fees: Vec<i64> = trades.iter().map(|it| amount(it.fee)).collect();
        // In the order in which they happened: the last one gives the last price.
        sqlx::query(
            "INSERT INTO trades (market, kind, quantity, price, buyer, seller, fees)
             SELECT market, kind, quantity, price, buyer, seller, fees
             FROM unnest($1, $2, $3, $4, $5, $6, $7) WITH ORDINALITY
                 AS new (market, kind, quantity, price, buyer, seller, fees, place)
             ORDER BY place",
        )
        .bind(&markets)
        .bind(&kinds)
        .bind(&quantities)
        .bind(&prices)
        .bind(&buyers)
        .bind(&sellers)
        .bind(&fees)
        .execute(change)
        .await?;
    }
    Ok(())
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
    let fame: Vec<i64> = characters.iter().map(|it| amount(it.fame.0)).collect();
    sqlx::query(
        "UPDATE characters
         SET x = new.x, y = new.y, health = new.health, gold = new.gold, fame = new.fame,
             saved_at = now()
         FROM unnest($1, $2, $3, $4, $5, $6) AS new (id, x, y, health, gold, fame)
         WHERE characters.id = new.id",
    )
    .bind(&ids)
    .bind(&xs)
    .bind(&ys)
    .bind(&healths)
    .bind(&gold)
    .bind(&fame)
    .execute(&mut *change)
    .await?;
    write_statuses(change, &ids, characters).await
}

/// The buffs that stay, as they are now: those that ended are gone.
async fn write_statuses(
    change: &mut PgConnection,
    ids: &[i64],
    characters: &[Character],
) -> Result<(), sqlx::Error> {
    let kept = || {
        characters
            .iter()
            .flat_map(|it| it.lasting.iter().map(|lasting| (it.id as i64, lasting)))
    };
    let owners: Vec<i64> = kept().map(|(owner, _)| owner).collect();
    let kinds: Vec<&str> = kept().map(|(_, (status, _))| status.key()).collect();
    let seconds: Vec<f32> = kept().map(|(_, (_, seconds))| *seconds).collect();
    sqlx::query("DELETE FROM character_statuses WHERE owner = ANY($1)")
        .bind(ids)
        .execute(&mut *change)
        .await?;
    if owners.is_empty() {
        return Ok(());
    }
    sqlx::query(
        "INSERT INTO character_statuses (owner, kind, seconds)
         SELECT owner, kind, seconds FROM unnest($1, $2, $3) AS new (owner, kind, seconds)",
    )
    .bind(&owners)
    .bind(&kinds)
    .bind(&seconds)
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

/// The owner and the standing pieces, as they are now: the fallen ones are gone.
async fn write_territory(
    change: &mut PgConnection,
    territory: &SavedTerritory,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO territories (id, owner) VALUES ($1, $2)
         ON CONFLICT (id) DO UPDATE SET owner = excluded.owner",
    )
    .bind(TERRITORY)
    .bind(territory.owner.key())
    .execute(&mut *change)
    .await?;
    sqlx::query("DELETE FROM territory_pieces WHERE territory = $1")
        .bind(TERRITORY)
        .execute(&mut *change)
        .await?;
    let (slots, healths): (Vec<i16>, Vec<f32>) = territory
        .pieces
        .iter()
        .enumerate()
        .filter_map(|(slot, health)| Some((slot as i16, (*health)?)))
        .unzip();
    sqlx::query(
        "INSERT INTO territory_pieces (territory, slot, health)
         SELECT $1, slot, health FROM unnest($2, $3) AS new (slot, health)",
    )
    .bind(TERRITORY)
    .bind(&slots)
    .bind(&healths)
    .execute(change)
    .await?;
    Ok(())
}

async fn write_guilds(change: &mut PgConnection, guilds: &Guilds) -> Result<(), sqlx::Error> {
    let members: Vec<i64> = guilds.0.keys().map(|id| *id as i64).collect();
    let names: Vec<&str> = guilds.0.values().map(|guild| guild.id.key()).collect();
    let ranks: Vec<&str> = guilds
        .0
        .values()
        .map(|guild| rank_key(guild.rank))
        .collect();
    sqlx::query("DELETE FROM guild_members")
        .execute(&mut *change)
        .await?;
    sqlx::query(
        "INSERT INTO guild_members (member, guild, rank)
         SELECT member, guild, rank FROM unnest($1, $2, $3) AS new (member, guild, rank)",
    )
    .bind(&members)
    .bind(&names)
    .bind(&ranks)
    .execute(change)
    .await?;
    Ok(())
}

/// Name of a rank in the database.
const fn rank_key(rank: GuildRank) -> &'static str {
    match rank {
        GuildRank::Leader => "leader",
        GuildRank::Recruit => "recruit",
    }
}

/// Where an item is.
#[derive(Clone, Copy)]
enum Holder {
    Character(i64, Place),
    Sack(Uuid),
    /// On sale.
    Order(i64),
    /// At a market, until this character collects it.
    Collector(i64, MarketId),
}

/// Whose items are written: what is not in the new rows is not theirs any more.
#[derive(Default)]
struct Emptied {
    owners: Vec<i64>,
    sacks: Vec<Uuid>,
    orders: Vec<i64>,
    collectors: Vec<i64>,
}

impl Emptied {
    fn is_empty(&self) -> bool {
        self.owners.is_empty()
            && self.sacks.is_empty()
            && self.orders.is_empty()
            && self.collectors.is_empty()
    }
}

/// Rows of the items, a list for each column: the way `unnest` takes them.
#[derive(Default)]
struct Rows {
    ids: Vec<Uuid>,
    owners: Vec<Option<i64>>,
    sacks: Vec<Option<Uuid>>,
    orders: Vec<Option<i64>>,
    collectors: Vec<Option<i64>>,
    markets: Vec<Option<&'static str>>,
    kinds: Vec<&'static str>,
    bags: Vec<Option<i16>>,
    worn: Vec<Option<&'static str>>,
    vaults: Vec<Option<i16>>,
    spells: Vec<String>,
    quantities: Vec<i16>,
    signatures: Vec<Option<String>>,
    runes: Vec<Option<&'static str>>,
    rarities: Vec<&'static str>,
    durabilities: Vec<i16>,
    broken_runes: Vec<bool>,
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
        let (mut owner, mut place, mut sack) = (None, None, None);
        let (mut order, mut collector, mut market) = (None, None, None);
        match holder {
            Holder::Character(id, where_to) => (owner, place) = (Some(id), Some(where_to)),
            Holder::Sack(id) => sack = Some(id),
            Holder::Order(id) => order = Some(id),
            Holder::Collector(id, at) => (collector, market) = (Some(id), Some(at.key())),
        }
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
        self.orders.push(order);
        self.collectors.push(collector);
        self.markets.push(market);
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
        self.runes.push(item.rune.map(|rune| rune.item().key()));
        self.rarities.push(item.rarity.key());
        // At most 10000, which fits.
        self.durabilities.push(item.durability as i16);
        self.broken_runes.push(item.rune_broken);
        Ok(())
    }
}

/// These holders have exactly these items from now on. Writes down what the
/// characters got and lost. An item that changes holder keeps its row.
async fn write_items(
    change: &mut PgConnection,
    emptied: &Emptied,
    rows: &Rows,
) -> Result<(), sqlx::Error> {
    if emptied.is_empty() {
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
    .bind(&emptied.owners)
    .bind(&rows.ids)
    .bind(&rows.kinds)
    .bind(&rows.owners)
    .execute(&mut *change)
    .await?;
    sqlx::query(
        "DELETE FROM items
         WHERE (
                 owner = ANY($1) OR sack = ANY($2) OR market_order = ANY($3) OR collector = ANY($4)
             )
             AND NOT EXISTS (SELECT FROM unnest($5) AS new (id) WHERE new.id = items.id)",
    )
    .bind(&emptied.owners)
    .bind(&emptied.sacks)
    .bind(&emptied.orders)
    .bind(&emptied.collectors)
    .bind(&rows.ids)
    .execute(&mut *change)
    .await?;
    // Who crafted an item is written once: no owner can change it.
    sqlx::query(
        "INSERT INTO items
             (id, owner, sack, kind, bag, worn, vault, vault_city, spells, quantity, created_by,
              market_order, collector, collect_market, rune, rarity, durability, rune_broken)
         SELECT id, owner, sack, kind, bag, worn, vault,
             CASE WHEN vault IS NOT NULL THEN $11 END,
             string_to_array(spells, ','), quantity, created_by,
             market_order, collector, collect_market, rune, rarity, durability, rune_broken
         FROM unnest($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $12, $13, $14, $15, $16, $17, $18)
             AS new (id, owner, sack, kind, bag, worn, vault, spells, quantity, created_by,
                 market_order, collector, collect_market, rune, rarity, durability, rune_broken)
         ON CONFLICT (id) DO UPDATE SET
             owner = excluded.owner,
             sack = excluded.sack,
             market_order = excluded.market_order,
             collector = excluded.collector,
             collect_market = excluded.collect_market,
             bag = excluded.bag,
             worn = excluded.worn,
             vault = excluded.vault,
             vault_city = excluded.vault_city,
             spells = excluded.spells,
             quantity = excluded.quantity,
             rune = excluded.rune,
             durability = excluded.durability,
             rune_broken = excluded.rune_broken",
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
    .bind(&rows.orders)
    .bind(&rows.collectors)
    .bind(&rows.markets)
    .bind(&rows.runes)
    .bind(&rows.rarities)
    .bind(&rows.durabilities)
    .bind(&rows.broken_runes)
    .execute(&mut *change)
    .await?;
    Ok(())
}

/// What the world needs before anybody enters.
pub struct Saved {
    pub sacks: Vec<SavedSack>,
    pub ledger: Ledger,
    pub exchange: Exchange,
    pub territory: SavedTerritory,
    pub guilds: Guilds,
}

/// The territory as it was left, or as it begins when it was never saved.
async fn load_territory(pool: &PgPool) -> Result<SavedTerritory, sqlx::Error> {
    let owner: Option<String> = sqlx::query_scalar("SELECT owner FROM territories WHERE id = $1")
        .bind(TERRITORY)
        .fetch_optional(pool)
        .await?;
    let Some(owner) = owner else {
        return Ok(Territory::default().saved());
    };
    let mut territory = SavedTerritory {
        owner: read_guild(owner)?,
        pieces: [None; SLOTS],
    };
    let rows = sqlx::query("SELECT slot, health FROM territory_pieces WHERE territory = $1")
        .bind(TERRITORY)
        .fetch_all(pool)
        .await?;
    for row in &rows {
        let slot: i16 = row.try_get("slot")?;
        let piece = usize::try_from(slot)
            .ok()
            .and_then(|slot| territory.pieces.get_mut(slot))
            .ok_or_else(|| unknown("territory slot", slot.to_string()))?;
        *piece = Some(row.try_get("health")?);
    }
    Ok(territory)
}

async fn load_guilds(pool: &PgPool) -> Result<Guilds, sqlx::Error> {
    let rows = sqlx::query("SELECT member, guild, rank FROM guild_members")
        .fetch_all(pool)
        .await?;
    let mut guilds = Guilds::default();
    for row in &rows {
        let member: i64 = row.try_get("member")?;
        let rank: String = row.try_get("rank")?;
        let rank = [GuildRank::Leader, GuildRank::Recruit]
            .into_iter()
            .find(|known| rank_key(*known) == rank)
            .ok_or_else(|| unknown("rank", rank))?;
        let id = read_guild(row.try_get("guild")?)?;
        guilds.0.insert(member as u64, Guild { id, rank });
    }
    Ok(guilds)
}

fn read_guild(key: String) -> Result<GuildId, sqlx::Error> {
    GuildId::from_key(&key).ok_or_else(|| unknown("guild", key))
}

async fn load_markets(pool: &PgPool) -> Result<Exchange, sqlx::Error> {
    let mut items: HashMap<i64, Vec<Item>> = HashMap::new();
    let rows = sqlx::query(
        "SELECT market_order, id, kind, spells, quantity, created_by, rune, rarity, durability,
             rune_broken
         FROM items WHERE market_order IS NOT NULL ORDER BY id",
    )
    .fetch_all(pool)
    .await?;
    for row in &rows {
        let order: i64 = row.try_get("market_order")?;
        items.entry(order).or_default().push(read_item(row)?);
    }

    let rows = sqlx::query(
        "SELECT id, market, owner, side, kind, price, quantity, fee_rate, sold_value, fees_paid,
             extract(epoch FROM created_at)::bigint AS created_at
         FROM market_orders",
    )
    .fetch_all(pool)
    .await?;
    let orders = rows
        .iter()
        .map(|row| {
            let id: i64 = row.try_get("id")?;
            read_order(row, items.remove(&id).unwrap_or_default())
        })
        .collect::<Result<Vec<_>, _>>()?;

    let rows = sqlx::query(
        "SELECT collector, collect_market, id, kind, spells, quantity, created_by, rune, rarity,
             durability, rune_broken
         FROM items WHERE collector IS NOT NULL ORDER BY collector, kind, id",
    )
    .fetch_all(pool)
    .await?;
    let stored = rows
        .iter()
        .map(|row| {
            let person: i64 = row.try_get("collector")?;
            let market = read_market(row, "collect_market")?;
            let item = read_item(row)?;
            Ok((person as u64, Stored { market, item }))
        })
        .collect::<Result<Vec<_>, sqlx::Error>>()?;

    let rows = sqlx::query(
        "SELECT DISTINCT ON (market, kind) market, kind, price
         FROM trades ORDER BY market, kind, id DESC",
    )
    .fetch_all(pool)
    .await?;
    let mut last_prices = Vec::new();
    for row in &rows {
        let price: i32 = row.try_get("price")?;
        let kind: String = row.try_get("kind")?;
        let market: String = row.try_get("market")?;
        // The sale of something that is not in the game any more.
        if let (Some(market), Some(kind)) = (MarketId::from_key(&market), ItemId::from_key(&kind)) {
            last_prices.push((market, kind, price as u32));
        }
    }
    Ok(Exchange::restore(orders, stored, last_prices))
}

fn read_market(row: &PgRow, column: &str) -> Result<MarketId, sqlx::Error> {
    let market: String = row.try_get(column)?;
    MarketId::from_key(&market).ok_or_else(|| unknown("market", market))
}

fn read_order(row: &PgRow, items: Vec<Item>) -> Result<MarketOrder, sqlx::Error> {
    let side: String = row.try_get("side")?;
    let kind: String = row.try_get("kind")?;
    let quantity: i32 = row.try_get("quantity")?;
    let order = MarketOrder {
        id: OrderId(row.try_get::<i64, _>("id")? as u64),
        market: read_market(row, "market")?,
        owner: row.try_get::<i64, _>("owner")? as u64,
        side: Side::from_key(&side).ok_or_else(|| unknown("side", side))?,
        kind: ItemId::from_key(&kind).ok_or_else(|| unknown("item", kind))?,
        price: row.try_get::<i32, _>("price")? as u32,
        left: u16::try_from(quantity).map_err(|_| unknown("quantity", quantity.to_string()))?,
        items,
        tab: Tab {
            rate: Rate(row.try_get::<i32, _>("fee_rate")? as u32),
            sold: row.try_get::<i64, _>("sold_value")? as u64,
            paid: row.try_get::<i64, _>("fees_paid")? as u64,
        },
        created_at: row.try_get::<i64, _>("created_at")? as u64,
    };
    // What is on sale is really there.
    let pieces: u32 = order.items.iter().map(|item| u32::from(item.count)).sum();
    let expected = match order.side {
        Side::Sell => u32::from(order.left),
        Side::Buy => 0,
    };
    if pieces != expected {
        return Err(unknown("pieces of the order", order.id.0.to_string()));
    }
    Ok(order)
}

pub async fn load_world(pool: &PgPool) -> Result<Saved, sqlx::Error> {
    let mut sacks = Vec::new();
    let rows = sqlx::query("SELECT id, name, x, y, gold, seconds FROM sacks ORDER BY id")
        .fetch_all(pool)
        .await?;
    for row in &rows {
        let id: Uuid = row.try_get("id")?;
        let items = sqlx::query(
            "SELECT id, kind, spells, quantity, created_by, rune, rarity, durability, rune_broken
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
    Ok(Saved {
        sacks,
        ledger,
        exchange: load_markets(pool).await?,
        territory: load_territory(pool).await?,
        guilds: load_guilds(pool).await?,
    })
}

/// The table refuses negative amounts.
fn read_gold(row: &PgRow) -> Result<u64, sqlx::Error> {
    Ok(row.try_get::<i64, _>("gold")? as u64)
}

pub async fn load(pool: &PgPool, id: u64) -> Result<Character, sqlx::Error> {
    let row = sqlx::query("SELECT name, x, y, health, gold, fame FROM characters WHERE id = $1")
        .bind(id as i64)
        .fetch_one(pool)
        .await?;
    let position: (Option<f32>, Option<f32>) = (row.try_get("x")?, row.try_get("y")?);
    let mut inventory = Inventory::empty();
    let rows = sqlx::query(
        "SELECT id, kind, bag, worn, vault, vault_city, spells, quantity, created_by, rune,
             rarity, durability, rune_broken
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
    let rows = sqlx::query("SELECT kind, seconds FROM character_statuses WHERE owner = $1")
        .bind(id as i64)
        .fetch_all(pool)
        .await?;
    let mut lasting = Vec::new();
    for row in &rows {
        // One that left the game is only a bonus less: it does not stop anybody.
        if let Some(status) = StatusId::from_key(row.try_get("kind")?) {
            lasting.push((status, row.try_get("seconds")?));
        }
    }
    Ok(Character {
        id,
        name: row.try_get("name")?,
        position: position.0.zip(position.1).map(Vec2::from),
        health: row.try_get("health")?,
        inventory,
        gold: Gold(read_gold(&row)?),
        fame: Fame(row.try_get::<i64, _>("fame")? as u64),
        lasting,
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
    let rune_key: Option<String> = row.try_get("rune")?;
    let id = ItemId::from_key(&kind).ok_or_else(|| unknown("item", kind))?;
    let mut item = Item::new(id);
    item.rune = rune_key
        .and_then(|key| ItemId::from_key(&key))
        .and_then(Rune::from_item)
        .filter(|_| id.is_runic());
    // Without its rune there is nothing broken.
    item.rune_broken = row.try_get::<bool, _>("rune_broken")? && item.rune.is_some();
    let rarity: String = row.try_get("rarity")?;
    item.rarity = Rarity::from_key(&rarity).ok_or_else(|| unknown("rarity", rarity))?;
    let durability: i16 = row.try_get("durability")?;
    item.durability =
        u16::try_from(durability).map_err(|_| unknown("durability", durability.to_string()))?;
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
