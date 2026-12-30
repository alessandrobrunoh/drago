//! What is on sale, what is wanted and what was sold, read from the database of
//! the game. No person and no order leaves it: the queries do not even ask for
//! them.

use std::{
    collections::{BTreeMap, HashMap},
    sync::Arc,
    time::{Duration, Instant},
};

use axum::{
    body::Bytes,
    extract::{Path, State},
    http::header,
    response::{IntoResponse, Response},
};
use drago_content::{ItemId, MarketId, Rune};
use drago_rules::items::rarity::Rarity;
use serde::Serialize;
use sqlx::{PgPool, Row, postgres::PgRow};
use tokio::sync::Mutex;

use crate::Refusal;

/// How long prices and orders are good: many visitors must not weigh on the game.
const FRESH: Duration = Duration::from_secs(5);
/// How long statistics and history are good: they read many more sales.
const FRESH_PAST: Duration = Duration::from_secs(60);
/// Blocks of 24 hours in the week of the statistics.
const BLOCKS: usize = 7;

/// One answer that can be asked.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Key {
    Market(MarketId),
    Item(MarketId, ItemId),
    History(MarketId, ItemId),
}

/// The last value read, and when.
type Slot<T> = Mutex<Option<(Instant, T)>>;
/// The statistics of the items of a market that were ever sold.
type Statistics = Arc<HashMap<ItemId, Stats>>;

pub(crate) struct Markets {
    pool: PgPool,
    /// Made at the start with every key, so asking cannot make it grow. Who
    /// reads an answer holds its lock: the others wait for it.
    cache: HashMap<Key, Slot<Bytes>>,
    /// Older than the overview that shows them, made in the same way.
    statistics: HashMap<MarketId, Slot<Statistics>>,
}

impl Markets {
    pub(crate) fn new(pool: PgPool) -> Self {
        let cache = MarketId::ALL
            .into_iter()
            .flat_map(|market| {
                let items = ItemId::ALL
                    .into_iter()
                    .flat_map(move |item| [Key::Item(market, item), Key::History(market, item)]);
                items.chain([Key::Market(market)])
            })
            .map(|key| (key, Slot::default()))
            .collect();
        let statistics = MarketId::ALL
            .into_iter()
            .map(|market| (market, Slot::default()))
            .collect();
        Self {
            pool,
            cache,
            statistics,
        }
    }

    async fn answer(&self, key: Key) -> Result<Response, Refusal> {
        let slot = self.cache.get(&key).ok_or(Refusal::Unknown)?;
        let fresh = match key {
            Key::History(..) => FRESH_PAST,
            Key::Market(_) | Key::Item(..) => FRESH,
        };
        let body = kept(slot, fresh, self.read(key)).await.map_err(|problem| {
            tracing::error!("il mercato non si legge: {problem}");
            Refusal::Unavailable
        })?;
        Ok(([(header::CONTENT_TYPE, "application/json")], body).into_response())
    }

    async fn read(&self, key: Key) -> Result<Bytes, sqlx::Error> {
        let body = match key {
            Key::Market(market) => serde_json::to_vec(&self.read_overview(market).await?),
            Key::Item(market, item) => serde_json::to_vec(&self.read_detail(market, item).await?),
            Key::History(market, item) => {
                serde_json::to_vec(&self.read_history(market, item).await?)
            }
        };
        Ok(body.expect("only texts and numbers").into())
    }

    async fn read_overview(&self, market: MarketId) -> Result<Overview, sqlx::Error> {
        // By key, as the catalog.
        let mut items: BTreeMap<&str, Summary> = BTreeMap::new();
        // Cheapest first and dearest first: the first one seen is the best.
        for (item, offer) in self.sells(market, None).await? {
            let summary = summary(&mut items, item);
            summary.on_sale += offer.quantity;
            let best = summary.sell.get_or_insert(Price {
                price: offer.price,
                quantity: 0,
            });
            if best.price == offer.price {
                best.quantity += offer.quantity;
            }
        }
        for (item, wanted) in self.buys(market, None).await? {
            let summary = summary(&mut items, item);
            summary.wanted += wanted.quantity;
            summary.buy.get_or_insert(wanted);
        }
        for (item, price, at) in self.last_prices(market).await? {
            summary(&mut items, item).last = Some(Last { price, at });
        }
        let slot = &self.statistics[&market];
        let statistics = kept(slot, FRESH_PAST, self.read_statistics(market)).await?;
        for (item, stats) in statistics.iter() {
            if let Some(summary) = items.get_mut(item.key()) {
                summary.stats = *stats;
            }
        }
        Ok(Overview {
            market: market.key(),
            name: market.def().name,
            items: items.into_values().collect(),
        })
    }

    /// Day, week and change of every item, with two queries for the whole market.
    async fn read_statistics(&self, market: MarketId) -> Result<Statistics, sqlx::Error> {
        let mut statistics: HashMap<ItemId, Stats> = HashMap::new();
        // The last price of who was sold in the last 24 hours.
        let mut latest = HashMap::new();
        // Block 0 is the last 24 hours, block 1 the 24 before them, and so on.
        // Hours, not days: a day of the database can last 23 or 25.
        let rows = sqlx::query(
            "SELECT kind,
                 greatest(floor(extract(epoch FROM now() - at) / 86400), 0)::int AS block,
                 count(*) AS trades, sum(quantity)::bigint AS quantity,
                 sum(price::bigint * quantity)::bigint AS turnover,
                 min(price) AS low, max(price) AS high,
                 (array_agg(price ORDER BY id DESC))[1] AS latest
             FROM trades
             WHERE market = $1 AND at > now() - interval '168 hours'
             GROUP BY kind, block",
        )
        .bind(market.key())
        .fetch_all(&self.pool)
        .await?;
        for row in &rows {
            let Some(item) = known_item(row)? else {
                continue;
            };
            let block = usize::try_from(row.try_get::<i32, _>("block")?).unwrap_or_default();
            let sold = Period::new(row)?;
            let stats = statistics.entry(item).or_default();
            stats.spark[BLOCKS - 1 - block] = Some(sold.average);
            match &mut stats.week {
                Some(week) => week.add(sold),
                None => stats.week = Some(sold),
            }
            if block == 0 {
                stats.day = Some(sold);
                latest.insert(item, row.try_get::<i32, _>("latest")?);
            }
        }
        // What was paid before those 24 hours, however long ago.
        let rows = sqlx::query(
            "SELECT DISTINCT ON (kind) kind, price
             FROM trades WHERE market = $1 AND at <= now() - interval '24 hours'
             ORDER BY kind, id DESC",
        )
        .bind(market.key())
        .fetch_all(&self.pool)
        .await?;
        for row in &rows {
            let Some(item) = known_item(row)? else {
                continue;
            };
            let before: i32 = row.try_get("price")?;
            if let Some(&last) = latest.get(&item)
                && before > 0
            {
                let change = f64::from(last - before) * 1000.0 / f64::from(before);
                // Adding zero turns the -0 of a tiny fall into 0.
                statistics.entry(item).or_default().change = Some(change.round() / 10.0 + 0.0);
            }
        }
        Ok(Arc::new(statistics))
    }

    async fn read_detail(&self, market: MarketId, item: ItemId) -> Result<Detail, sqlx::Error> {
        let sells = self.sells(market, Some(item)).await?;
        let buys = self.buys(market, Some(item)).await?;
        Ok(Detail {
            market: market.key(),
            item: item.key(),
            sell: sells.into_iter().map(|(_, offer)| offer).collect(),
            buy: buys.into_iter().map(|(_, price)| price).collect(),
            trades: self.trades(market, item).await?,
        })
    }

    async fn read_history(&self, market: MarketId, item: ItemId) -> Result<History, sqlx::Error> {
        Ok(History {
            market: market.key(),
            item: item.key(),
            hours: self.buckets(market, item, "hour", "167 hours").await?,
            days: self.buckets(market, item, "day", "364 days").await?,
        })
    }

    /// The sales of an item by UTC `unit`: the one of now and those `before` it,
    /// all whole.
    async fn buckets(
        &self,
        market: MarketId,
        item: ItemId,
        unit: &str,
        before: &str,
    ) -> Result<Vec<Bucket>, sqlx::Error> {
        let rows = sqlx::query(
            r#"SELECT
                 to_char(date_trunc($3, at AT TIME ZONE 'UTC'),
                     'YYYY-MM-DD"T"HH24:MI:SS"Z"') AS at,
                 max(price) AS high, min(price) AS low,
                 count(*) AS trades, sum(quantity)::bigint AS quantity,
                 sum(price::bigint * quantity)::bigint AS turnover
             FROM trades
             WHERE market = $1 AND kind = $2
                 AND at >= (date_trunc($3, now() AT TIME ZONE 'UTC') - $4::interval)
                     AT TIME ZONE 'UTC'
             GROUP BY 1
             ORDER BY 1"#,
        )
        .bind(market.key())
        .bind(item.key())
        .bind(unit)
        .bind(before)
        .fetch_all(&self.pool)
        .await?;
        rows.iter()
            .map(|row| {
                let sold = Period::new(row)?;
                Ok(Bucket {
                    at: row.try_get("at")?,
                    high: sold.high,
                    low: sold.low,
                    average: sold.average,
                    quantity: sold.quantity,
                    trades: sold.trades,
                })
            })
            .collect()
    }

    /// What is on sale, equal pieces summed, cheapest first.
    async fn sells(
        &self,
        market: MarketId,
        item: Option<ItemId>,
    ) -> Result<Vec<(ItemId, Offer)>, sqlx::Error> {
        let rows = sqlx::query(
            "SELECT o.kind, o.price, i.rarity, i.durability, i.rune, i.rune_broken,
                 sum(i.quantity)::bigint AS quantity
             FROM market_orders o JOIN items i ON i.market_order = o.id
             WHERE o.market = $1 AND o.side = 'sell' AND ($2::text IS NULL OR o.kind = $2)
             GROUP BY o.kind, o.price, i.rarity, i.durability, i.rune, i.rune_broken",
        )
        .bind(market.key())
        .bind(item.map(ItemId::key))
        .fetch_all(&self.pool)
        .await?;
        // Different rows of the database can look the same to who reads.
        let mut offers: BTreeMap<_, i64> = BTreeMap::new();
        for row in &rows {
            let Some(item) = known_item(row)? else {
                continue;
            };
            let Some(rarity) = Rarity::from_key(row.try_get("rarity")?) else {
                continue;
            };
            let rune = match row.try_get::<Option<&str>, _>("rune")? {
                None => None,
                Some(key) => match ItemId::from_key(key).and_then(Rune::from_item) {
                    Some(rune) => Some(rune.key()),
                    None => continue,
                },
            };
            let price: i32 = row.try_get("price")?;
            let look = (
                price,
                rarity,
                percent(row.try_get("durability")?),
                rune,
                rune.is_some() && row.try_get("rune_broken")?,
                item.key(),
            );
            *offers.entry(look).or_default() += row.try_get::<i64, _>("quantity")?;
        }
        Ok(offers
            .into_iter()
            .filter_map(|(look, quantity)| {
                let (price, rarity, durability, rune, rune_broken, key) = look;
                let offer = Offer {
                    price,
                    quantity,
                    rarity: rarity.key(),
                    durability,
                    rune,
                    rune_broken,
                };
                Some((ItemId::from_key(key)?, offer))
            })
            .collect())
    }

    /// What is wanted, orders at the same price summed, highest first.
    async fn buys(
        &self,
        market: MarketId,
        item: Option<ItemId>,
    ) -> Result<Vec<(ItemId, Price)>, sqlx::Error> {
        let rows = sqlx::query(
            "SELECT kind, price, sum(quantity)::bigint AS quantity
             FROM market_orders
             WHERE market = $1 AND side = 'buy' AND ($2::text IS NULL OR kind = $2)
             GROUP BY kind, price
             ORDER BY price DESC",
        )
        .bind(market.key())
        .bind(item.map(ItemId::key))
        .fetch_all(&self.pool)
        .await?;
        let mut wanted = Vec::new();
        for row in &rows {
            if let Some(item) = known_item(row)? {
                let price = Price {
                    price: row.try_get("price")?,
                    quantity: row.try_get("quantity")?,
                };
                wanted.push((item, price));
            }
        }
        Ok(wanted)
    }

    /// The price of the last sale of each item.
    async fn last_prices(
        &self,
        market: MarketId,
    ) -> Result<Vec<(ItemId, i32, String)>, sqlx::Error> {
        let rows = sqlx::query(
            r#"SELECT DISTINCT ON (kind) kind, price,
                 to_char(at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS"Z"') AS at
             FROM trades WHERE market = $1
             ORDER BY kind, id DESC"#,
        )
        .bind(market.key())
        .fetch_all(&self.pool)
        .await?;
        let mut last = Vec::new();
        for row in &rows {
            if let Some(item) = known_item(row)? {
                last.push((item, row.try_get("price")?, row.try_get("at")?));
            }
        }
        Ok(last)
    }

    /// The last sales of an item, newest first.
    async fn trades(&self, market: MarketId, item: ItemId) -> Result<Vec<Trade>, sqlx::Error> {
        let rows = sqlx::query(
            r#"SELECT price, quantity,
                 to_char(at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS"Z"') AS at
             FROM trades WHERE market = $1 AND kind = $2
             ORDER BY id DESC LIMIT 50"#,
        )
        .bind(market.key())
        .bind(item.key())
        .fetch_all(&self.pool)
        .await?;
        rows.iter()
            .map(|row| {
                Ok(Trade {
                    price: row.try_get("price")?,
                    quantity: row.try_get("quantity")?,
                    at: row.try_get("at")?,
                })
            })
            .collect()
    }
}

/// The value in the slot, read again when it is older than `fresh`.
async fn kept<T: Clone>(
    slot: &Slot<T>,
    fresh: Duration,
    read: impl Future<Output = Result<T, sqlx::Error>>,
) -> Result<T, sqlx::Error> {
    let mut slot = slot.lock().await;
    if let Some((at, value)) = &*slot
        && at.elapsed() < fresh
    {
        return Ok(value.clone());
    }
    let value = read.await?;
    *slot = Some((Instant::now(), value.clone()));
    Ok(value)
}

/// Missing for what is not in the game any more.
fn known_item(row: &PgRow) -> Result<Option<ItemId>, sqlx::Error> {
    Ok(ItemId::from_key(row.try_get("kind")?))
}

/// The database keeps hundredths of a percentage.
pub(crate) fn percent(durability: i16) -> i16 {
    ((durability + 50) / 100).max(1)
}

/// The Gold for one piece, on average, with 2 decimals.
fn average(turnover: i64, quantity: i64) -> f64 {
    (turnover as f64 * 100.0 / quantity as f64).round() / 100.0
}

fn summary<'a>(items: &'a mut BTreeMap<&str, Summary>, item: ItemId) -> &'a mut Summary {
    items.entry(item.key()).or_insert_with(|| Summary {
        item: item.key(),
        sell: None,
        buy: None,
        last: None,
        on_sale: 0,
        wanted: 0,
        stats: Stats::default(),
    })
}

#[derive(Serialize)]
struct Overview {
    market: &'static str,
    name: &'static str,
    items: Vec<Summary>,
}

#[derive(Serialize)]
struct Summary {
    item: &'static str,
    sell: Option<Price>,
    buy: Option<Price>,
    last: Option<Last>,
    on_sale: i64,
    wanted: i64,
    #[serde(flatten)]
    stats: Stats,
}

/// What the sales say of an item.
#[derive(Clone, Copy, Default, Serialize)]
struct Stats {
    day: Option<Period>,
    week: Option<Period>,
    change: Option<f64>,
    /// The average of each block of the week, oldest first.
    spark: [Option<f64>; BLOCKS],
}

/// The sales of a span of time.
#[derive(Clone, Copy, Serialize)]
struct Period {
    trades: i64,
    quantity: i64,
    turnover: i64,
    average: f64,
    low: i32,
    high: i32,
}

impl Period {
    fn new(row: &PgRow) -> Result<Self, sqlx::Error> {
        let quantity = row.try_get("quantity")?;
        let turnover = row.try_get("turnover")?;
        Ok(Self {
            trades: row.try_get("trades")?,
            quantity,
            turnover,
            average: average(turnover, quantity),
            low: row.try_get("low")?,
            high: row.try_get("high")?,
        })
    }

    fn add(&mut self, other: Self) {
        self.trades += other.trades;
        self.quantity += other.quantity;
        self.turnover += other.turnover;
        self.average = average(self.turnover, self.quantity);
        self.low = self.low.min(other.low);
        self.high = self.high.max(other.high);
    }
}

#[derive(Serialize)]
struct Price {
    price: i32,
    quantity: i64,
}

#[derive(Serialize)]
struct Last {
    price: i32,
    at: String,
}

#[derive(Serialize)]
struct Detail {
    market: &'static str,
    item: &'static str,
    sell: Vec<Offer>,
    buy: Vec<Price>,
    trades: Vec<Trade>,
}

#[derive(Serialize)]
struct Offer {
    price: i32,
    quantity: i64,
    rarity: &'static str,
    durability: i16,
    rune: Option<&'static str>,
    rune_broken: bool,
}

#[derive(Serialize)]
struct Trade {
    price: i32,
    quantity: i32,
    at: String,
}

#[derive(Serialize)]
struct History {
    market: &'static str,
    item: &'static str,
    hours: Vec<Bucket>,
    days: Vec<Bucket>,
}

/// The sales of one hour or day.
#[derive(Serialize)]
struct Bucket {
    at: String,
    high: i32,
    low: i32,
    average: f64,
    quantity: i64,
    trades: i64,
}

pub(crate) async fn overview(
    State(markets): State<Arc<Markets>>,
    Path(market): Path<String>,
) -> Result<Response, Refusal> {
    let market = MarketId::from_key(&market).ok_or(Refusal::Unknown)?;
    markets.answer(Key::Market(market)).await
}

pub(crate) async fn detail(
    State(markets): State<Arc<Markets>>,
    Path((market, item)): Path<(String, String)>,
) -> Result<Response, Refusal> {
    let (market, item) = known(&market, &item)?;
    markets.answer(Key::Item(market, item)).await
}

pub(crate) async fn history(
    State(markets): State<Arc<Markets>>,
    Path((market, item)): Path<(String, String)>,
) -> Result<Response, Refusal> {
    let (market, item) = known(&market, &item)?;
    markets.answer(Key::History(market, item)).await
}

fn known(market: &str, item: &str) -> Result<(MarketId, ItemId), Refusal> {
    let market = MarketId::from_key(market).ok_or(Refusal::Unknown)?;
    let item = ItemId::from_key(item).ok_or(Refusal::Unknown)?;
    Ok((market, item))
}
