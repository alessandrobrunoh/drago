//! Every way to sell and to buy. A single function concludes all the sales, so
//! that they cannot follow different rules: see [`Exchange::conclude`].
//!
//! Each request is checked whole before anything changes: who gets a no keeps
//! everything as it was.

use bevy::{
    platform::collections::{HashMap, HashSet},
    prelude::*,
};
use serde::{Deserialize, Serialize};

use super::{
    book::{Book, MarketOrder, OrderId, Side},
    fees::{Rate, Tab},
};
use crate::{
    config::{HIGHEST_PRICE, ORDER_PIECES, ORDER_PLACES},
    gold::{Gold, GoldReason, Ledger},
    items::{
        catalog::{ItemId, MarketId},
        chest::Chest,
        inventory::{Inventory, Item, Place, join, split},
    },
};

/// Why a market says no.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Refusal {
    /// The markets do not accept this item.
    NotTradable,
    /// A price or a number of pieces that nobody can ask for.
    WrongNumbers,
    /// Nothing is left at the price that the person saw.
    Gone,
    NoGold,
    /// What should be sold is not in the bag.
    NoItem,
    /// Too many orders and things to collect.
    NoPlace,
    FullBag,
    /// A request takes only items without wear and without a rune: this one can
    /// only be put on sale.
    NotAsNew,
}

/// What a person takes out of the bag to sell it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Goods {
    /// Pieces of a material, wherever they are.
    Pieces { kind: ItemId, count: u16 },
    /// The item in a slot of the bag, if it is still this one.
    Single { slot: u8, kind: ItemId },
}

impl Goods {
    pub fn kind(self) -> ItemId {
        match self {
            Self::Pieces { kind, .. } | Self::Single { kind, .. } => kind,
        }
    }

    pub fn count(self) -> u16 {
        match self {
            Self::Pieces { count, .. } => count,
            Self::Single { .. } => 1,
        }
    }

    fn check(self, inventory: &Inventory) -> Result<(), Refusal> {
        check_kind(self.kind(), self.count())?;
        let is_there = match self {
            Self::Pieces { kind, count } => {
                if !kind.def().stacks() {
                    return Err(Refusal::WrongNumbers);
                }
                inventory.count(kind) >= u32::from(count)
            }
            Self::Single { slot, kind } => {
                if kind.def().stacks() {
                    return Err(Refusal::WrongNumbers);
                }
                inventory
                    .get(Place::Bag(slot.into()), &Chest::default())
                    .is_some_and(|item| item.id == kind)
            }
        };
        is_there.then_some(()).ok_or(Refusal::NoItem)
    }

    /// Whether these goods can answer a request, which names only the kind.
    /// Needs [`Self::check`] first.
    pub fn answers_requests(self, inventory: &Inventory) -> bool {
        match self {
            Self::Pieces { .. } => true,
            Self::Single { slot, .. } => inventory
                .get(Place::Bag(slot.into()), &Chest::default())
                .is_some_and(|item| item.is_untouched()),
        }
    }

    /// Takes so many pieces out of the bag. Needs [`Self::check`] first.
    fn take(self, inventory: &mut Inventory, count: u16) -> Vec<Item> {
        match self {
            Self::Pieces { kind, .. } => inventory
                .take_pieces(kind, count.into())
                .unwrap_or_default(),
            Self::Single { slot, kind } => inventory
                .take_from(Place::Bag(slot.into()), kind)
                .into_iter()
                .collect(),
        }
    }
}

/// Who stands at a market, with a copy of what they own. After a yes the copy is
/// what they own.
#[derive(Clone, Debug)]
pub struct Customer {
    /// Number of the character.
    pub id: u64,
    pub market: MarketId,
    /// What the market and the merchant ask together for a sale.
    pub rate: Rate,
    pub inventory: Inventory,
    pub gold: Gold,
}

/// What happened to who asked.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Receipt {
    /// Pieces sold, bought or collected at once.
    pub count: u16,
    /// Gold received or spent for them, fees of the sale already taken.
    pub gold: u64,
    /// Pieces that wait in a new order.
    pub waiting: u16,
    /// Whether something did not fit in the bag and must be collected.
    pub is_stored: bool,
}

/// Something that waits for its owner at a market.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stored {
    pub market: MarketId,
    pub item: Item,
}

/// A concluded sale.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Trade {
    pub market: MarketId,
    pub kind: ItemId,
    pub count: u16,
    pub price: u32,
    pub buyer: u64,
    pub seller: u64,
    pub fee: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Sold,
    Bought,
    /// An order lasted too long.
    Ended,
}

/// Something to give or to tell to who is not asking anything.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Notice {
    pub person: u64,
    pub market: MarketId,
    pub event: Event,
    pub kind: ItemId,
    pub count: u16,
    /// Theirs from now on.
    pub gold: u64,
}

/// Pieces of an order that somebody takes.
#[derive(Clone, Copy, Debug)]
struct Deal {
    order: OrderId,
    price: u32,
    count: u16,
}

impl Deal {
    fn value(&self) -> u64 {
        u64::from(self.price) * u64::from(self.count)
    }
}

/// Who closes a deal at once, with the items that change hands.
struct Taker {
    id: u64,
    goods: Vec<Item>,
    tab: Tab,
}

/// What changed since the last time it was saved.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MarketChanges {
    pub orders: Vec<MarketOrder>,
    /// Orders that are not there any more.
    pub closed: Vec<OrderId>,
    /// Everything that each of these people has to collect.
    pub stored: Vec<(u64, Vec<Stored>)>,
    pub trades: Vec<Trade>,
    /// Gold for people who are not in the world.
    pub credits: Vec<(u64, u64)>,
}

impl MarketChanges {
    pub fn is_empty(&self) -> bool {
        self.orders.is_empty()
            && self.closed.is_empty()
            && self.stored.is_empty()
            && self.trades.is_empty()
            && self.credits.is_empty()
    }
}

/// All the markets of the game.
#[derive(Resource, Clone, Debug, Default)]
pub struct Exchange {
    books: [Book; MarketId::ALL.len()],
    /// By number of the character.
    stored: HashMap<u64, Vec<Stored>>,
    last_prices: HashMap<(MarketId, ItemId), u32>,
    /// Number of the last order.
    last_id: u64,
    /// Goes up at every change, for who shows the orders.
    version: u64,
    notices: Vec<Notice>,
    // What to save.
    changed_orders: HashSet<(MarketId, OrderId)>,
    changed_people: HashSet<u64>,
    trades: Vec<Trade>,
    credits: HashMap<u64, u64>,
}

impl Exchange {
    /// The markets as they were saved.
    pub fn restore(
        orders: Vec<MarketOrder>,
        stored: Vec<(u64, Stored)>,
        last_prices: Vec<(MarketId, ItemId, u32)>,
    ) -> Self {
        let mut exchange = Self::default();
        for order in orders {
            exchange.last_id = exchange.last_id.max(order.id.0);
            exchange.books[order.market as usize].insert(order);
        }
        for (person, item) in stored {
            exchange.stored.entry(person).or_default().push(item);
        }
        for (market, kind, price) in last_prices {
            exchange.last_prices.insert((market, kind), price);
        }
        exchange
    }

    pub fn book(&self, market: MarketId) -> &Book {
        &self.books[market as usize]
    }

    /// What a person has to collect at a market, in the order in which it is
    /// shown.
    pub fn stored(&self, person: u64, market: MarketId) -> impl Iterator<Item = Item> {
        let all = self.stored.get(&person).into_iter().flatten();
        all.filter(move |kept| kept.market == market)
            .map(|kept| kept.item)
    }

    /// Places taken by a person at a market, out of [`ORDER_PLACES`].
    pub fn places(&self, person: u64, market: MarketId) -> usize {
        self.book(market).of(person).count() + self.stored(person, market).count()
    }

    pub fn last_price(&self, market: MarketId, kind: ItemId) -> Option<u32> {
        self.last_prices.get(&(market, kind)).copied()
    }

    pub fn version(&self) -> u64 {
        self.version
    }

    /// Gold in the orders of who buys.
    pub fn locked_gold(&self) -> u64 {
        let orders = self.books.iter().flat_map(Book::iter);
        orders.map(MarketOrder::locked_gold).sum()
    }

    /// Everything that is neither in a bag nor on the ground.
    pub fn items(&self) -> impl Iterator<Item = Item> {
        let orders = self.books.iter().flat_map(Book::iter);
        let on_sale = orders.flat_map(|order| order.items.iter().copied());
        let stored = self.stored.values().flatten().map(|kept| kept.item);
        on_sale.chain(stored)
    }

    /// Buys a material at once from the lowest price, for this sum at most.
    pub fn buy(
        &mut self,
        who: &mut Customer,
        kind: ItemId,
        count: u16,
        most: u64,
        ledger: &mut Ledger,
    ) -> Result<Receipt, Refusal> {
        check_kind(kind, count)?;
        if !kind.def().stacks() {
            return Err(Refusal::WrongNumbers);
        }
        if who.gold.0 < most {
            return Err(Refusal::NoGold);
        }
        let deals = self.find_deals(who, kind, Side::Sell, count, HIGHEST_PRICE, most);
        self.take_deals(who, &deals, ledger)
    }

    /// Buys the item of an order, at the price that the person saw.
    pub fn buy_single(
        &mut self,
        who: &mut Customer,
        id: OrderId,
        price: u32,
        ledger: &mut Ledger,
    ) -> Result<Receipt, Refusal> {
        let order = self.book(who.market).get(id).filter(|order| {
            order.side == Side::Sell
                && order.price == price
                && order.owner != who.id
                && !order.kind.def().stacks()
        });
        let deal = Deal {
            order: order.ok_or(Refusal::Gone)?.id,
            price,
            count: 1,
        };
        if who.gold.0 < deal.value() {
            return Err(Refusal::NoGold);
        }
        self.take_deals(who, &[deal], ledger)
    }

    /// The buyer takes what these orders sell. The Gold is enough.
    fn take_deals(
        &mut self,
        who: &mut Customer,
        deals: &[Deal],
        ledger: &mut Ledger,
    ) -> Result<Receipt, Refusal> {
        if deals.is_empty() {
            return Err(Refusal::Gone);
        }
        let cost = deals.iter().map(Deal::value).sum();
        if !who.gold.take(cost) {
            return Err(Refusal::NoGold);
        }
        let mut taker = Taker {
            id: who.id,
            goods: Vec::new(),
            tab: Tab::default(),
        };
        for deal in deals {
            self.conclude(who.market, *deal, &mut taker, ledger);
        }
        let is_stored = self.deliver(who, taker.goods);
        Ok(Receipt {
            count: count_of(deals),
            gold: cost,
            waiting: 0,
            is_stored,
        })
    }

    /// Sells at once from the highest offer, down to this price at most. What
    /// nobody wants stays in the bag.
    pub fn sell(
        &mut self,
        who: &mut Customer,
        goods: Goods,
        least: u32,
        ledger: &mut Ledger,
    ) -> Result<Receipt, Refusal> {
        goods.check(&who.inventory)?;
        let (kind, count) = (goods.kind(), goods.count());
        let deals = self.find_deals(who, kind, Side::Buy, count, least.max(1), u64::MAX);
        if deals.is_empty() {
            return Err(Refusal::Gone);
        }
        if !goods.answers_requests(&who.inventory) {
            return Err(Refusal::NotAsNew);
        }
        let mut taker = Taker {
            id: who.id,
            goods: goods.take(&mut who.inventory, count_of(&deals)),
            tab: Tab::new(who.rate),
        };
        for deal in &deals {
            self.conclude(who.market, *deal, &mut taker, ledger);
        }
        let gold = taker.tab.sold - taker.tab.paid;
        who.gold.add(gold);
        Ok(Receipt {
            count: count_of(&deals),
            gold,
            ..Receipt::default()
        })
    }

    /// Puts something on sale. Who already offers this price, or more, gets it
    /// at once at their own price.
    pub fn place_sale(
        &mut self,
        who: &mut Customer,
        goods: Goods,
        price: u32,
        now: u64,
        ledger: &mut Ledger,
    ) -> Result<Receipt, Refusal> {
        check_price(price)?;
        goods.check(&who.inventory)?;
        let (kind, count) = (goods.kind(), goods.count());
        // What is worn or has a rune waits for who chooses it, whatever the
        // requests offer.
        let deals = if goods.answers_requests(&who.inventory) {
            self.find_deals(who, kind, Side::Buy, count, price, u64::MAX)
        } else {
            Vec::new()
        };
        let sold = deals.iter().map(Deal::value).sum::<u64>();
        let left = count - count_of(&deals);
        let order_fee = self.price_of_waiting(who, price, left)?;
        let received = sold - who.rate.of(sold).min(sold);
        if who.gold.0 + received < order_fee {
            return Err(Refusal::NoGold);
        }

        let mut taker = Taker {
            id: who.id,
            goods: goods.take(&mut who.inventory, count),
            tab: Tab::new(who.rate),
        };
        for deal in &deals {
            self.conclude(who.market, *deal, &mut taker, ledger);
        }
        let gold = taker.tab.sold - taker.tab.paid;
        who.gold.add(gold);
        if left > 0 {
            who.gold.take(order_fee);
            ledger.count(GoldReason::OrderFees, order_fee);
            let id = self.next_id();
            self.place(MarketOrder {
                id,
                market: who.market,
                owner: who.id,
                side: Side::Sell,
                kind,
                price,
                left,
                items: taker.goods,
                tab: taker.tab,
                created_at: now,
            });
        }
        Ok(Receipt {
            count: count_of(&deals),
            gold,
            waiting: left,
            is_stored: false,
        })
    }

    /// Offers a price for something. What is already on sale for this price, or
    /// for less, is bought at once.
    pub fn place_request(
        &mut self,
        who: &mut Customer,
        kind: ItemId,
        count: u16,
        price: u32,
        now: u64,
        ledger: &mut Ledger,
    ) -> Result<Receipt, Refusal> {
        check_price(price)?;
        check_kind(kind, count)?;
        let deals = self.find_deals(who, kind, Side::Sell, count, price, u64::MAX);
        let left = count - count_of(&deals);
        let order_fee = self.price_of_waiting(who, price, left)?;
        let locked = u64::from(price) * u64::from(left);
        let spent = deals.iter().map(Deal::value).sum::<u64>();
        if who.gold.0 < spent + locked + order_fee {
            return Err(Refusal::NoGold);
        }

        let mut receipt = Receipt::default();
        if !deals.is_empty() {
            receipt = self.take_deals(who, &deals, ledger)?;
        }
        if left > 0 {
            who.gold.take(locked + order_fee);
            ledger.count(GoldReason::OrderFees, order_fee);
            receipt.waiting = left;
            let id = self.next_id();
            self.place(MarketOrder {
                id,
                market: who.market,
                owner: who.id,
                side: Side::Buy,
                kind,
                price,
                left,
                items: Vec::new(),
                tab: Tab::default(),
                created_at: now,
            });
        }
        Ok(receipt)
    }

    /// Ends an order: the items wait to be collected, the Gold comes back.
    pub fn cancel(&mut self, who: &mut Customer, id: OrderId) -> Result<Receipt, Refusal> {
        let order = self.book(who.market).get(id);
        order
            .filter(|order| order.owner == who.id)
            .ok_or(Refusal::Gone)?;
        let gold = self
            .close(who.market, id)
            .map_or(0, |order| order.locked_gold());
        who.gold.add(gold);
        Ok(Receipt {
            gold,
            ..Receipt::default()
        })
    }

    /// Moves to the bag one of the things to collect, if it is still this one,
    /// or as many as possible.
    pub fn collect(
        &mut self,
        who: &mut Customer,
        what: Option<(u8, ItemId)>,
    ) -> Result<Receipt, Refusal> {
        let all = self.stored.remove(&who.id).unwrap_or_default();
        let (mut kept, mut count, mut place) = (Vec::new(), 0_u16, 0_u8);
        let mut is_found = false;
        for Stored { market, item } in all {
            let is_here = market == who.market;
            let is_asked = is_here && what.is_none_or(|(at, kind)| at == place && kind == item.id);
            // Who asks for everything may have more things than a number can say.
            place = place.saturating_add(is_here.into());
            if !is_asked {
                kept.push(Stored { market, item });
                continue;
            }
            is_found = true;
            let left = who.inventory.add_some(item);
            count += u16::from(item.count - left.map_or(0, |item| item.count));
            kept.extend(left.map(|item| Stored { market, item }));
        }
        let is_stored = kept.iter().any(|kept| kept.market == who.market);
        if !kept.is_empty() {
            self.stored.insert(who.id, kept);
        }
        if count == 0 {
            return Err(if is_found {
                Refusal::FullBag
            } else {
                Refusal::Gone
            });
        }
        self.version += 1;
        self.changed_people.insert(who.id);
        Ok(Receipt {
            count,
            is_stored,
            ..Receipt::default()
        })
    }

    /// Ends the orders that lasted too long.
    pub fn end_old(&mut self, now: u64) {
        let old: Vec<_> = self
            .books
            .iter()
            .flat_map(Book::iter)
            .filter(|order| order.ends_at() <= now)
            .map(|order| (order.market, order.id))
            .collect();
        for (market, id) in old {
            let Some(order) = self.close(market, id) else {
                continue;
            };
            self.notify(Notice {
                person: order.owner,
                market,
                event: Event::Ended,
                kind: order.kind,
                count: order.left,
                gold: order.locked_gold(),
            });
        }
    }

    /// What to give and to tell, once.
    pub fn take_notices(&mut self) -> Vec<Notice> {
        std::mem::take(&mut self.notices)
    }

    pub fn has_notices(&self) -> bool {
        !self.notices.is_empty()
    }

    /// Gold for somebody who is not in the world: who saves must give it.
    pub fn credit(&mut self, person: u64, gold: u64) {
        *self.credits.entry(person).or_default() += gold;
    }

    pub fn has_changes(&self) -> bool {
        !(self.changed_orders.is_empty()
            && self.changed_people.is_empty()
            && self.trades.is_empty()
            && self.credits.is_empty())
    }

    /// What changed since the last call. Every item in it passes through `number`
    /// first.
    pub fn take_changes(&mut self, mut number: impl FnMut(&mut Item)) -> MarketChanges {
        let mut changes = MarketChanges {
            trades: std::mem::take(&mut self.trades),
            credits: self.credits.drain().collect(),
            ..MarketChanges::default()
        };
        for (market, id) in self.changed_orders.drain() {
            match self.books[market as usize].get_mut(id) {
                Some(order) => {
                    order.items.iter_mut().for_each(&mut number);
                    changes.orders.push(order.clone());
                }
                None => changes.closed.push(id),
            }
        }
        for person in self.changed_people.drain() {
            let stored = self.stored.get_mut(&person).map(|stored| {
                for kept in stored.iter_mut() {
                    number(&mut kept.item);
                }
                stored.clone()
            });
            changes.stored.push((person, stored.unwrap_or_default()));
        }
        changes
    }

    /// Orders that suit the customer, from the best one, until there are enough
    /// pieces or no more Gold. Nobody trades with themselves.
    fn find_deals(
        &self,
        who: &Customer,
        kind: ItemId,
        side: Side,
        count: u16,
        limit: u32,
        mut budget: u64,
    ) -> Vec<Deal> {
        let mut left = count;
        let mut deals = Vec::new();
        for order in self.book(who.market).line(kind, side) {
            if left == 0 || !side.suits(order.price, limit) {
                break;
            }
            // A request never takes something worn or with a rune.
            let is_touched = order.items.first().is_some_and(|item| !item.is_untouched());
            if order.owner == who.id || is_touched {
                continue;
            }
            let affordable = budget / u64::from(order.price);
            let count = left
                .min(order.left)
                .min(affordable.try_into().unwrap_or(u16::MAX));
            if count == 0 {
                break;
            }
            let deal = Deal {
                order: order.id,
                price: order.price,
                count,
            };
            left -= count;
            budget -= deal.value();
            deals.push(deal);
        }
        deals
    }

    /// The only place where something is sold: pieces of an order pass to or from
    /// the goods of the taker. The Gold of the taker moves elsewhere, all at once.
    fn conclude(&mut self, market: MarketId, deal: Deal, taker: &mut Taker, ledger: &mut Ledger) {
        let book = &mut self.books[market as usize];
        let Some(order) = book.get_mut(deal.order) else {
            debug_assert!(false, "an order that is not there any more");
            return;
        };
        let (value, count) = (deal.value(), deal.count);
        let (kind, owner, side) = (order.kind, order.owner, order.side);
        order.left -= count;
        let is_over = order.left == 0;
        let (buyer, seller, fee) = match side {
            Side::Sell => {
                taker.goods.extend(take(&mut order.items, count));
                (taker.id, owner, order.tab.charge(value))
            }
            Side::Buy => (owner, taker.id, taker.tab.charge(value)),
        };
        if is_over {
            book.remove(deal.order);
        }
        self.version += 1;
        self.changed_orders.insert((market, deal.order));
        self.last_prices.insert((market, kind), deal.price);
        ledger.count(GoldReason::SaleFees, fee);
        self.trades.push(Trade {
            market,
            kind,
            count,
            price: deal.price,
            buyer,
            seller,
            fee,
        });
        let (event, gold) = match side {
            Side::Sell => (Event::Sold, value - fee),
            Side::Buy => {
                for item in take(&mut taker.goods, count) {
                    self.store(owner, market, item);
                }
                (Event::Bought, 0)
            }
        };
        self.notify(Notice {
            person: owner,
            market,
            event,
            kind,
            count,
            gold,
        });
    }

    /// Puts what was bought in the bag. Returns whether something did not fit,
    /// and must be collected.
    fn deliver(&mut self, who: &mut Customer, goods: Vec<Item>) -> bool {
        let mut is_stored = false;
        for item in goods {
            if let Some(left) = who.inventory.add_some(item) {
                self.store(who.id, who.market, left);
                is_stored = true;
            }
        }
        is_stored
    }

    /// Fee of an order that waits with so many pieces. Refused when there are too
    /// many already.
    fn price_of_waiting(&self, who: &Customer, price: u32, left: u16) -> Result<u64, Refusal> {
        if left == 0 {
            return Ok(0);
        }
        if self.places(who.id, who.market) >= ORDER_PLACES {
            return Err(Refusal::NoPlace);
        }
        Ok(order_fee(who.market, price, left))
    }

    fn next_id(&mut self) -> OrderId {
        self.last_id += 1;
        OrderId(self.last_id)
    }

    fn place(&mut self, order: MarketOrder) {
        self.version += 1;
        self.changed_orders.insert((order.market, order.id));
        self.books[order.market as usize].insert(order);
    }

    /// Takes an order away, and stores its items for the owner.
    fn close(&mut self, market: MarketId, id: OrderId) -> Option<MarketOrder> {
        let mut order = self.books[market as usize].remove(id)?;
        self.version += 1;
        self.changed_orders.insert((market, id));
        for item in std::mem::take(&mut order.items) {
            self.store(order.owner, market, item);
        }
        Some(order)
    }

    fn store(&mut self, person: u64, market: MarketId, item: Item) {
        self.version += 1;
        self.changed_people.insert(person);
        let all = self.stored.entry(person).or_default();
        let here = all.iter_mut().filter(|kept| kept.market == market);
        if let Some(item) = join(here.map(|kept| &mut kept.item), item) {
            all.push(Stored { market, item });
        }
    }

    /// Many sales to the same person are told together.
    fn notify(&mut self, notice: Notice) {
        let same = self.notices.iter_mut().find(|other| {
            (other.person, other.market, other.event, other.kind)
                == (notice.person, notice.market, notice.event, notice.kind)
        });
        if let Some(same) = same {
            same.count = same.count.saturating_add(notice.count);
            same.gold += notice.gold;
        } else {
            self.notices.push(notice);
        }
    }
}

/// Gold to pay for an order that waits with so many pieces.
pub fn order_fee(market: MarketId, price: u32, left: u16) -> u64 {
    Rate::of_orders(market).of(u64::from(price) * u64::from(left))
}

fn count_of(deals: &[Deal]) -> u16 {
    deals.iter().map(|deal| deal.count).sum()
}

/// Takes so many pieces from the end of some piles.
fn take(piles: &mut Vec<Item>, count: u16) -> Vec<Item> {
    let mut left = u32::from(count);
    let mut taken = Vec::new();
    while left > 0
        && let Some(pile) = piles.pop()
    {
        let mut pile = Some(pile);
        if let Some(pieces) = split(&mut pile, left) {
            left -= u32::from(pieces.count);
            taken.push(pieces);
        }
        piles.extend(pile);
    }
    taken
}

fn check_kind(kind: ItemId, count: u16) -> Result<(), Refusal> {
    let most = if kind.def().stacks() { ORDER_PIECES } else { 1 };
    if !kind.def().tradable {
        Err(Refusal::NotTradable)
    } else if (1..=most).contains(&count) {
        Ok(())
    } else {
        Err(Refusal::WrongNumbers)
    }
}

fn check_price(price: u32) -> Result<(), Refusal> {
    if (1..=HIGHEST_PRICE).contains(&price) {
        Ok(())
    } else {
        Err(Refusal::WrongNumbers)
    }
}
