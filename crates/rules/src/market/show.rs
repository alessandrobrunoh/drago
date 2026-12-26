//! What who stands at a market sees: only what changed, and not too often.

use bevy::prelude::*;
use bevy_replicon::prelude::*;

use super::{
    Detail, Level, MarketNews, MarketPage, Own, OwnOrder, Quote, Single,
    book::{MarketOrder, Side},
    now,
    trade::Exchange,
};
use crate::{
    actors::Player,
    config::MARKET_REQUESTS,
    items::{
        catalog::{ItemId, MarketId, NpcId},
        crafting::AtCrafter,
    },
    net::Controller,
};

/// Seconds between two updates of the same page, at least.
const SHOW_EVERY: f32 = 0.5;
/// Prices shown on each side of an item.
const LEVELS: usize = 30;
/// Items sold one by one in a page.
pub const PAGE: usize = 50;

/// Somebody is looking at a market. It comes and goes with
/// [`AtCrafter`], and exists only where the rules run.
#[derive(Component, Debug)]
pub(super) struct Visit {
    pub npc: NpcId,
    market: MarketId,
    /// The open item, and the first of its single pieces to show.
    kind: Option<ItemId>,
    from: u32,
    /// Requests that can still be made now. They come back with time.
    allowance: f32,
    last_request: f32,
    /// Version of the markets in the last pages, and when they were sent.
    /// Nothing when something must be sent soon.
    version: Option<u64>,
    shown_at: f32,
    // The last pages.
    quotes: Vec<Quote>,
    detail: Option<Detail>,
    own: Option<Own>,
}

impl Visit {
    fn new(npc: NpcId, market: MarketId) -> Self {
        Self {
            npc,
            market,
            kind: None,
            from: 0,
            allowance: MARKET_REQUESTS as f32,
            last_request: 0.0,
            version: None,
            shown_at: f32::MIN,
            quotes: Vec::new(),
            detail: None,
            own: None,
        }
    }

    /// Whether one more request is allowed now; if so it is counted.
    pub fn may_ask(&mut self, now: f32) -> bool {
        let most = MARKET_REQUESTS as f32;
        let back = (now - self.last_request).max(0.0) * most;
        self.allowance = (self.allowance + back).min(most);
        self.last_request = now;
        let is_allowed = self.allowance >= 1.0;
        if is_allowed {
            self.allowance -= 1.0;
        }
        is_allowed
    }

    pub fn look(&mut self, kind: Option<ItemId>, from: u32) {
        self.kind = kind;
        self.from = from;
        // Who closes an item and opens it again must receive it again.
        self.detail = None;
        self.hurry();
    }

    /// Who asked something does not wait to see what happened.
    pub fn hurry(&mut self) {
        self.version = None;
        self.shown_at = f32::MIN;
    }
}

type Visitor = (
    Entity,
    &'static Player,
    &'static Controller,
    Option<&'static AtCrafter>,
    Option<&'static mut Visit>,
);

pub(super) fn show_markets(
    mut commands: Commands,
    time: Res<Time>,
    exchange: Res<Exchange>,
    mut people: Query<Visitor, Or<(With<AtCrafter>, With<Visit>)>>,
    mut outbox: MessageWriter<ToClients<MarketNews>>,
) {
    let seconds = time.elapsed_secs();
    for (entity, player, controller, at, visit) in &mut people {
        let open = at.and_then(|at| Some((at.0, at.0.def().opens?)));
        let (Some((npc, market)), Some(client)) = (open, controller.0) else {
            if visit.is_some() {
                commands.entity(entity).remove::<Visit>();
            }
            continue;
        };
        let Some(mut visit) = visit.filter(|visit| visit.npc == npc) else {
            commands.entity(entity).insert(Visit::new(npc, market));
            continue;
        };
        if visit.version == Some(exchange.version()) || seconds - visit.shown_at < SHOW_EVERY {
            continue;
        }
        visit.version = Some(exchange.version());
        visit.shown_at = seconds;

        let mut pages = Vec::new();
        let quotes = quotes(&exchange, visit.market, player.id);
        // The first time even an empty list is news.
        if visit.own.is_none() || visit.quotes != quotes {
            visit.quotes.clone_from(&quotes);
            pages.push(MarketPage::Quotes(quotes));
        }
        let own = own(&exchange, visit.market, player.id);
        if visit.own.as_ref() != Some(&own) {
            visit.own = Some(own.clone());
            pages.push(MarketPage::Own(own));
        }
        let detail = visit
            .kind
            .map(|kind| detail(&exchange, visit.market, player.id, kind, visit.from));
        if visit.detail != detail {
            visit.detail.clone_from(&detail);
            pages.extend(detail.map(MarketPage::Detail));
        }
        outbox.write_batch(pages.into_iter().map(|page| ToClients {
            targets: SendTargets::Single(client),
            message: MarketNews { npc, page },
        }));
    }
}

/// Orders of the others, from who is served first.
fn others(
    exchange: &Exchange,
    market: MarketId,
    person: u64,
    kind: ItemId,
    side: Side,
) -> impl Iterator<Item = &MarketOrder> {
    let line = exchange.book(market).line(kind, side);
    line.filter(move |order| order.owner != person)
}

fn quotes(exchange: &Exchange, market: MarketId, person: u64) -> Vec<Quote> {
    let best = |kind, side| {
        others(exchange, market, person, kind, side)
            .next()
            .map(|order| order.price)
    };
    ItemId::ALL
        .into_iter()
        .map(|kind| Quote {
            kind,
            ask: best(kind, Side::Sell),
            bid: best(kind, Side::Buy),
        })
        .filter(|quote| quote.ask.is_some() || quote.bid.is_some())
        .collect()
}

fn detail(
    exchange: &Exchange,
    market: MarketId,
    person: u64,
    kind: ItemId,
    from: u32,
) -> Detail {
    let levels = |side| {
        let mut levels: Vec<Level> = Vec::new();
        for order in others(exchange, market, person, kind, side) {
            let price = order.price;
            if levels.last().is_none_or(|level| level.price != price) {
                if levels.len() == LEVELS {
                    break;
                }
                levels.push(Level { price, count: 0 });
            }
            if let Some(level) = levels.last_mut() {
                level.count += u32::from(order.left);
            }
        }
        levels
    };
    let singles = || {
        others(exchange, market, person, kind, Side::Sell)
            .filter(|_| !kind.def().stacks())
            .filter_map(|order| {
                Some(Single {
                    order: order.id,
                    price: order.price,
                    item: *order.items.first()?,
                })
            })
    };
    Detail {
        kind,
        asks: levels(Side::Sell),
        bids: levels(Side::Buy),
        last_price: exchange.last_price(market, kind),
        singles: singles().skip(from as usize).take(PAGE).collect(),
        from,
        singles_count: singles().count() as u32,
    }
}

fn own(exchange: &Exchange, market: MarketId, person: u64) -> Own {
    let now = now();
    let orders = exchange.book(market).of(person).map(|order| {
        let hours = order.ends_at().saturating_sub(now).div_ceil(60 * 60);
        OwnOrder {
            id: order.id,
            side: order.side,
            kind: order.kind,
            price: order.price,
            left: order.left,
            item: order
                .items
                .first()
                .copied()
                .filter(|_| !order.kind.def().stacks()),
            hours: hours.try_into().unwrap_or(u16::MAX),
        }
    });
    Own {
        orders: orders.collect(),
        stored: exchange.stored(person, market).collect(),
    }
}
