//! What is on sale and what is wanted, read from the database of the game. No
//! person and no order leaves it: the queries do not even ask for them.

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

/// How long an answer is good: many visitors must not weigh on the game.
const FRESH: Duration = Duration::from_secs(5);

/// One answer that can be asked: a whole market, or one of its items.
type Key = (MarketId, Option<ItemId>);
/// The last answer, and when it was read.
type Slot = Mutex<Option<(Instant, Bytes)>>;

pub(crate) struct Markets {
    pool: PgPool,
    /// Made at the start with every key, so asking cannot make it grow. Who
    /// reads an answer holds its lock: the others wait for it.
    cache: HashMap<Key, Slot>,
}

impl Markets {
    pub(crate) fn new(pool: PgPool) -> Self {
        let cache = MarketId::ALL
            .into_iter()
            .flat_map(|market| {
                let items = ItemId::ALL.into_iter().map(Some);
                items.chain([None]).map(move |item| (market, item))
            })
            .map(|key| (key, Slot::default()))
            .collect();
        Self { pool, cache }
    }

    async fn answer(&self, key: Key) -> Result<Response, Refusal> {
        let mut slot = self.cache.get(&key).ok_or(Refusal::Unknown)?.lock().await;
        let body = match &*slot {
            Some((at, body)) if at.elapsed() < FRESH => body.clone(),
            _ => {
                let body = self.read(key).await.map_err(|problem| {
                    tracing::error!("il mercato non si legge: {problem}");
                    Refusal::Unavailable
                })?;
                *slot = Some((Instant::now(), body.clone()));
                body
            }
        };
        Ok(([(header::CONTENT_TYPE, "application/json")], body).into_response())
    }

    async fn read(&self, (market, item): Key) -> Result<Bytes, sqlx::Error> {
        let body = match item {
            None => serde_json::to_vec(&self.read_overview(market).await?),
            Some(item) => serde_json::to_vec(&self.read_detail(market, item).await?),
        };
        Ok(body.expect("only texts and numbers").into())
    }

    async fn read_overview(&self, market: MarketId) -> Result<Overview, sqlx::Error> {
        // By key, as the catalog.
        let mut items: BTreeMap<&str, Summary> = BTreeMap::new();
        // Cheapest first and dearest first: the first one seen is the best.
        for (item, offer) in self.sells(market, None).await? {
            let best = summary(&mut items, item).sell.get_or_insert(Price {
                price: offer.price,
                quantity: 0,
            });
            if best.price == offer.price {
                best.quantity += offer.quantity;
            }
        }
        for (item, wanted) in self.buys(market, None).await? {
            summary(&mut items, item).buy.get_or_insert(wanted);
        }
        for (item, price, at) in self.last_prices(market).await? {
            summary(&mut items, item).last = Some(Last { price, at });
        }
        Ok(Overview {
            market: market.key(),
            name: market.def().name,
            items: items.into_values().collect(),
        })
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

/// Missing for what is not in the game any more.
fn known_item(row: &PgRow) -> Result<Option<ItemId>, sqlx::Error> {
    Ok(ItemId::from_key(row.try_get("kind")?))
}

/// The database keeps hundredths of a percentage.
pub(crate) fn percent(durability: i16) -> i16 {
    ((durability + 50) / 100).max(1)
}

fn summary<'a>(items: &'a mut BTreeMap<&str, Summary>, item: ItemId) -> &'a mut Summary {
    items.entry(item.key()).or_insert_with(|| Summary {
        item: item.key(),
        sell: None,
        buy: None,
        last: None,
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

pub(crate) async fn overview(
    State(markets): State<Arc<Markets>>,
    Path(market): Path<String>,
) -> Result<Response, Refusal> {
    let market = MarketId::from_key(&market).ok_or(Refusal::Unknown)?;
    markets.answer((market, None)).await
}

pub(crate) async fn detail(
    State(markets): State<Arc<Markets>>,
    Path((market, item)): Path<(String, String)>,
) -> Result<Response, Refusal> {
    let market = MarketId::from_key(&market).ok_or(Refusal::Unknown)?;
    let item = ItemId::from_key(&item).ok_or(Refusal::Unknown)?;
    markets.answer((market, Some(item))).await
}
