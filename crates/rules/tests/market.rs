//! The markets: who buys what, at which price, and what the fees take. Items and
//! Gold are always as many as before.

mod common;

use std::collections::BTreeMap;

use bevy::prelude::*;
use bevy_replicon::prelude::*;
use common::{ARENA, Game, START};
use drago_rules::{
    combat::spells::SpellId,
    config::{BAG_SLOTS, HIGHEST_PRICE, MARKET_REQUESTS, ORDER_DAYS, ORDER_PIECES, ORDER_PLACES},
    gold::{Gold, GoldReason, Ledger},
    items::{
        catalog::{ItemId, MarketId, NpcId},
        chest::Chest,
        crafting::AtCrafter,
        inventory::{Inventory, Item, Place, Signature},
    },
    market::{
        Level, MarketCommand, MarketNews, MarketPage,
        book::{OrderId, Side},
        fees::Rate,
        total_of,
        trade::{Customer, Event, Exchange, Goods, Receipt, Refusal},
    },
    world::grid::Map,
};

const NOW: u64 = 1_800_000_000;
/// The market and a merchant in the middle of the city.
const RATE: Rate = Rate(500);
const WOOD: ItemId = ItemId::LightWood;

const ANNA: u64 = 1;
const BRUNO: u64 = 2;
const CARLA: u64 = 3;

fn person(id: u64, items: &[Item]) -> Customer {
    let mut inventory = Inventory::empty();
    for item in items {
        assert!(inventory.add(*item));
    }
    Customer {
        id,
        market: MarketId::Market,
        rate: RATE,
        inventory,
        gold: Gold(1000),
    }
}

fn wood(count: u8) -> Item {
    Item::stack(WOOD, count)
}

fn pieces(count: u16) -> Goods {
    Goods::Pieces { kind: WOOD, count }
}

fn single(slot: u8, kind: ItemId) -> Goods {
    Goods::Single { slot, kind }
}

fn signed(kind: ItemId, name: &str) -> Item {
    let mut item = Item::new(kind);
    item.created_by = Signature::new(name);
    item
}

/// The markets, with everything that they take away written down.
#[derive(Default)]
struct Markets {
    exchange: Exchange,
    ledger: Ledger,
}

impl Markets {
    fn sell_at(&mut self, who: &mut Customer, goods: Goods, price: u32) -> Receipt {
        self.exchange
            .place_sale(who, goods, price, NOW, &mut self.ledger)
            .expect("the order is accepted")
    }

    fn ask_at(&mut self, who: &mut Customer, kind: ItemId, count: u16, price: u32) -> Receipt {
        self.exchange
            .place_request(who, kind, count, price, NOW, &mut self.ledger)
            .expect("the order is accepted")
    }

    fn buy(&mut self, who: &mut Customer, count: u16, most: u64) -> Result<Receipt, Refusal> {
        self.exchange.buy(who, WOOD, count, most, &mut self.ledger)
    }

    fn sell(&mut self, who: &mut Customer, goods: Goods, least: u32) -> Result<Receipt, Refusal> {
        self.exchange.sell(who, goods, least, &mut self.ledger)
    }

    /// Gives the Gold of the sales to who is here, and returns it.
    fn pay(&mut self, who: &mut Customer) -> u64 {
        let notices = self.exchange.take_notices();
        let own = notices.iter().filter(|notice| notice.person == who.id);
        let gold = own.map(|notice| notice.gold).sum();
        who.gold.add(gold);
        gold
    }

    fn fees(&self) -> u64 {
        self.ledger.total(GoldReason::SaleFees) + self.ledger.total(GoldReason::OrderFees)
    }

    /// Orders of a person where they are now.
    fn orders(&self, who: &Customer) -> Vec<(OrderId, u16)> {
        let own = self.exchange.book(who.market).of(who.id);
        own.map(|order| (order.id, order.left)).collect()
    }

    fn stored(&self, who: &Customer) -> Vec<Item> {
        self.exchange.stored(who.id, who.market).collect()
    }
}

#[test]
fn what_was_gathered_is_sold_a_little_at_a_time() {
    let mut markets = Markets::default();
    let mut anna = person(ANNA, &[wood(40)]);
    let mut bruno = person(BRUNO, &[]);
    let receipt = markets.sell_at(&mut anna, pieces(30), 5);
    assert_eq!((receipt.count, receipt.waiting), (0, 30));
    assert_eq!(anna.inventory.count(WOOD), 10);
    // 1% of 150, rounded up.
    assert_eq!(anna.gold, Gold(998));

    let receipt = markets.buy(&mut bruno, 12, 60).unwrap();
    assert_eq!((receipt.count, receipt.gold), (12, 60));
    assert_eq!(bruno.inventory.count(WOOD), 12);
    assert_eq!(bruno.gold, Gold(940));
    assert_eq!(markets.orders(&anna)[0].1, 18);
    // 5% of 60 stays at the market.
    assert_eq!(markets.pay(&mut anna), 57);
    assert_eq!(markets.fees(), 2 + 3);
    let last = markets.exchange.last_price(MarketId::Market, WOOD);
    assert_eq!(last, Some(5));
}

#[test]
fn who_buys_never_pays_more_than_what_they_confirmed() {
    for is_someone_faster in [false, true] {
        let mut markets = Markets::default();
        let mut anna = person(ANNA, &[wood(30)]);
        let mut bruno = person(BRUNO, &[]);
        markets.sell_at(&mut anna, pieces(20), 9);
        markets.sell_at(&mut anna, pieces(10), 8);
        let levels = [
            Level {
                price: 8,
                count: 10,
            },
            Level {
                price: 9,
                count: 20,
            },
        ];
        assert_eq!(total_of(&levels, 15), (15, 125));
        assert_eq!(total_of(&levels, 99), (30, 260));
        if is_someone_faster {
            let mut carla = person(CARLA, &[]);
            markets.buy(&mut carla, 10, 80).unwrap();
        }
        let receipt = markets.buy(&mut bruno, 15, 125).unwrap();
        let expected = if is_someone_faster {
            // Thirteen at 9 are 117: one more is too much.
            (13, 117)
        } else {
            (15, 125)
        };
        assert_eq!((receipt.count, receipt.gold), expected);
        assert_eq!(bruno.gold, Gold(1000 - expected.1));
        assert_eq!(bruno.inventory.count(WOOD), u32::from(expected.0));
    }
}

#[test]
fn who_waits_receives_the_very_item_that_was_sold() {
    let mut markets = Markets::default();
    let mut anna = person(ANNA, &[]);
    anna.gold = Gold(600);
    markets.ask_at(&mut anna, ItemId::RunicSabre2, 1, 400);
    // The price is kept aside, and 1% is paid.
    assert_eq!(anna.gold, Gold(196));
    assert_eq!(markets.exchange.locked_gold(), 400);

    let mut sword = signed(ItemId::RunicSabre2, "Carla");
    assert!(sword.choose(SpellId::RunicDance));
    let mut bruno = person(BRUNO, &[sword]);
    let receipt = markets
        .sell(&mut bruno, single(0, ItemId::RunicSabre2), 400)
        .unwrap();
    assert_eq!((receipt.count, receipt.gold), (1, 380));
    assert_eq!(bruno.gold, Gold(1380));
    let notices = markets.exchange.take_notices();
    assert_eq!((notices[0].person, notices[0].event), (ANNA, Event::Bought));
    assert_eq!(markets.stored(&anna), [sword]);
    markets
        .exchange
        .collect(&mut anna, Some((0, ItemId::RunicSabre2)))
        .unwrap();
    let own = anna.inventory.get(Place::Bag(0), &Chest::default());
    assert_eq!(own, Some(sword));
    assert!(markets.stored(&anna).is_empty());
}

#[test]
fn who_buys_a_bow_chooses_which_one() {
    let mut markets = Markets::default();
    let bows = ["Anna", "Carla", "Dario"].map(|name| signed(ItemId::RunicLongbow2, name));
    let mut anna = person(ANNA, &bows);
    for (slot, price) in [(0, 300), (1, 200), (2, 250)] {
        markets.sell_at(&mut anna, single(slot, ItemId::RunicLongbow2), price);
    }
    let line: Vec<_> = markets
        .exchange
        .book(MarketId::Market)
        .line(ItemId::RunicLongbow2, Side::Sell)
        .map(|order| (order.id, order.price, order.items[0]))
        .collect();
    assert_eq!(
        line.iter().map(|it| it.1).collect::<Vec<_>>(),
        [200, 250, 300]
    );
    let (id, price, bow) = line[1];

    let mut bruno = person(BRUNO, &[]);
    let mut try_to_buy = |bruno: &mut Customer, price| {
        let Markets { exchange, ledger } = &mut markets;
        exchange.buy_single(bruno, id, price, ledger)
    };
    // At another price it is another agreement.
    assert_eq!(try_to_buy(&mut bruno, 200), Err(Refusal::Gone));
    assert_eq!(bruno.gold, Gold(1000));
    assert!(try_to_buy(&mut bruno, price).is_ok());
    let own = bruno.inventory.get(Place::Bag(0), &Chest::default());
    assert_eq!(own, Some(bow));
    let mut carla = person(CARLA, &[]);
    assert_eq!(try_to_buy(&mut carla, price), Err(Refusal::Gone));
}

#[test]
fn a_merchant_far_from_the_middle_asks_for_less() {
    let city = Map::open_with_city(START, ARENA).city.expect("a city");
    let rate = |npc| Rate::of_merchant(&city, npc);
    let (middle, gate) = (rate(NpcId::Merchant), rate(NpcId::GateMerchant));
    assert!(middle.0 <= 200 && gate.0 < middle.0, "{middle:?} {gate:?}");
    let received = |merchant: Rate| {
        let mut markets = Markets::default();
        let mut anna = person(ANNA, &[]);
        markets.ask_at(&mut anna, ItemId::RunicSabre, 1, 400);
        let mut bruno = person(BRUNO, &[Item::new(ItemId::RunicSabre)]);
        bruno.rate = Rate::of_sales(MarketId::Market) + merchant;
        let receipt = markets.sell(&mut bruno, single(0, ItemId::RunicSabre), 400);
        receipt.unwrap().gold
    };
    // Both merchants have the same orders.
    assert!(received(gate) > received(middle));
}

#[test]
fn the_two_markets_know_nothing_of_each_other() {
    let mut markets = Markets::default();
    let mut anna = person(ANNA, &[wood(20)]);
    markets.sell_at(&mut anna, pieces(10), 5);
    let id = markets.orders(&anna)[0].0;
    anna.market = MarketId::BlackMarket;
    assert!(markets.orders(&anna).is_empty());
    let cancelled = markets.exchange.cancel(&mut anna, id);
    assert_eq!(cancelled, Err(Refusal::Gone));
    let mut bruno = person(BRUNO, &[]);
    bruno.market = MarketId::BlackMarket;
    assert_eq!(markets.buy(&mut bruno, 1, 5), Err(Refusal::Gone));

    // What waits in one is not in the other either.
    anna.market = MarketId::Market;
    markets.exchange.cancel(&mut anna, id).unwrap();
    assert_eq!(markets.stored(&anna), [wood(10)]);
    anna.market = MarketId::BlackMarket;
    assert!(markets.stored(&anna).is_empty());
    let collected = markets.exchange.collect(&mut anna, None);
    assert_eq!(collected, Err(Refusal::Gone));
}

#[test]
fn an_order_pays_the_rounding_only_once() {
    let mut markets = Markets::default();
    let mut anna = person(ANNA, &[wood(99)]);
    let mut bruno = person(BRUNO, &[]);
    markets.sell_at(&mut anna, pieces(99), 3);
    for _ in 0..99 {
        markets.buy(&mut bruno, 1, 3).unwrap();
    }
    // 5% of 297 is 14.85. Piece by piece it would have been 99.
    assert_eq!(markets.ledger.total(GoldReason::SaleFees), 15);
    assert_eq!(markets.pay(&mut anna), 297 - 15);

    // The smallest sale gives nothing, but it does not cost anything more.
    let mut carla = person(CARLA, &[wood(1)]);
    markets.ask_at(&mut bruno, WOOD, 1, 1);
    let receipt = markets.sell(&mut carla, pieces(1), 1).unwrap();
    assert_eq!((receipt.count, receipt.gold), (1, 0));
    assert_eq!(carla.gold, Gold(1000));
}

#[test]
fn nobody_trades_with_themselves() {
    let mut markets = Markets::default();
    let mut anna = person(ANNA, &[wood(20)]);
    markets.sell_at(&mut anna, pieces(10), 5);
    let mine = markets.orders(&anna)[0].0;
    assert_eq!(markets.buy(&mut anna, 10, 50), Err(Refusal::Gone));
    // Her own offer waits beside her own sale.
    let receipt = markets.ask_at(&mut anna, WOOD, 4, 6);
    assert_eq!((receipt.count, receipt.waiting), (0, 4));
    assert_eq!(markets.sell(&mut anna, pieces(4), 6), Err(Refusal::Gone));
    let mut bruno = person(BRUNO, &[wood(4)]);
    // She meets the others all the same.
    let receipt = markets.sell_at(&mut bruno, pieces(4), 2);
    assert_eq!((receipt.count, receipt.waiting), (4, 0));
    // At the price of who was there first, and without paying for an order.
    assert_eq!(receipt.gold, 24 - 2);
    assert_eq!(markets.orders(&anna), [(mine, 10)]);
}

#[test]
fn the_oldest_of_two_equal_prices_is_first() {
    let mut markets = Markets::default();
    let mut anna = person(ANNA, &[wood(5)]);
    let mut bruno = person(BRUNO, &[wood(5)]);
    markets.sell_at(&mut anna, pieces(5), 7);
    markets.sell_at(&mut bruno, pieces(5), 7);
    let mut carla = person(CARLA, &[]);
    markets.buy(&mut carla, 6, 42).unwrap();
    assert!(markets.orders(&anna).is_empty());
    assert_eq!(markets.orders(&bruno)[0].1, 4);
}

#[test]
fn twenty_places_and_no_more() {
    let mut markets = Markets::default();
    let mut anna = person(ANNA, &[wood(50)]);
    for _ in 0..ORDER_PLACES {
        markets.sell_at(&mut anna, pieces(1), 5);
    }
    let before = (anna.inventory.clone(), anna.gold);
    let try_again = |markets: &mut Markets, anna: &mut Customer| {
        let Markets { exchange, ledger } = markets;
        exchange.place_sale(anna, pieces(1), 5, NOW, ledger)
    };
    assert_eq!(try_again(&mut markets, &mut anna), Err(Refusal::NoPlace));
    assert_eq!((anna.inventory.clone(), anna.gold), before);

    // What waits to be collected takes a place too.
    let first = markets.orders(&anna)[0].0;
    markets.exchange.cancel(&mut anna, first).unwrap();
    assert_eq!(try_again(&mut markets, &mut anna), Err(Refusal::NoPlace));
    markets.exchange.collect(&mut anna, None).unwrap();
    assert!(try_again(&mut markets, &mut anna).is_ok());
    // The other market has its own places.
    anna.market = MarketId::BlackMarket;
    assert!(try_again(&mut markets, &mut anna).is_ok());
}

#[test]
fn an_order_ends_after_thirty_days() {
    let mut markets = Markets::default();
    let mut anna = person(ANNA, &[wood(20)]);
    let mut bruno = person(BRUNO, &[]);
    markets.sell_at(&mut anna, pieces(20), 9);
    markets.ask_at(&mut bruno, WOOD, 10, 5);
    let end = NOW + ORDER_DAYS * 24 * 60 * 60;
    markets.exchange.end_old(end - 1);
    assert_eq!(markets.orders(&anna).len(), 1);
    markets.exchange.end_old(end);
    assert!(markets.orders(&anna).is_empty() && markets.orders(&bruno).is_empty());
    assert_eq!(markets.stored(&anna), [wood(20)]);
    // The offered Gold comes back, the fee does not.
    assert_eq!(markets.pay(&mut bruno), 50);
    assert_eq!(bruno.gold, Gold(999));
}

#[test]
fn what_does_not_fit_in_the_bag_waits() {
    let mut markets = Markets::default();
    let mut anna = person(ANNA, &[wood(60)]);
    markets.sell_at(&mut anna, pieces(60), 1);
    let full = vec![Item::new(ItemId::RunicLongbow); BAG_SLOTS - 1];
    let mut bruno = person(BRUNO, &full);
    assert!(bruno.inventory.add(wood(80)));
    let receipt = markets.buy(&mut bruno, 60, 60).unwrap();
    assert!(receipt.is_stored && receipt.count == 60);
    assert_eq!(bruno.inventory.count(WOOD), 99);
    assert_eq!(markets.stored(&bruno), [wood(41)]);
    let collected = markets.exchange.collect(&mut bruno, None);
    assert_eq!(collected, Err(Refusal::FullBag));
    assert_eq!(markets.stored(&bruno), [wood(41)]);
    // With room for some of them, some of them arrive.
    assert!(bruno.inventory.take(WOOD, 10));
    let collected = markets.exchange.collect(&mut bruno, None).unwrap();
    assert!(collected.count == 10 && collected.is_stored);
    assert_eq!(markets.stored(&bruno), [wood(31)]);
}

#[test]
fn strange_requests_change_nothing() {
    let mut markets = Markets::default();
    let mut anna = person(ANNA, &[wood(5), Item::new(ItemId::RunicLongbow)]);
    let before = (anna.inventory.clone(), anna.gold);
    let Markets { exchange, ledger } = &mut markets;
    for (goods, price, refusal) in [
        (pieces(0), 5, Refusal::WrongNumbers),
        (pieces(6), 5, Refusal::NoItem),
        (pieces(ORDER_PIECES + 1), 5, Refusal::WrongNumbers),
        (pieces(5), 0, Refusal::WrongNumbers),
        (pieces(5), HIGHEST_PRICE + 1, Refusal::WrongNumbers),
        // Wood is not sold by slot, and a bow is not sold in pieces.
        (single(0, WOOD), 5, Refusal::WrongNumbers),
        (
            Goods::Pieces {
                kind: ItemId::RunicLongbow,
                count: 1,
            },
            5,
            Refusal::WrongNumbers,
        ),
        // Not what is there, and a slot that does not exist.
        (single(1, ItemId::RunicSabre), 5, Refusal::NoItem),
        (single(255, ItemId::RunicLongbow), 5, Refusal::NoItem),
        // The fee for this order is more than she has.
        (
            single(1, ItemId::RunicLongbow),
            HIGHEST_PRICE,
            Refusal::NoGold,
        ),
    ] {
        let result = exchange.place_sale(&mut anna, goods, price, NOW, ledger);
        assert_eq!(result, Err(refusal), "{goods:?} at {price}");
    }
    // Nobody can have the wooden sword of somebody else.
    let sword = ItemId::WoodenSword;
    let result = exchange.place_sale(&mut anna, single(1, sword), 5, NOW, ledger);
    assert_eq!(result, Err(Refusal::NotTradable));
    let result = exchange.place_request(&mut anna, sword, 1, 5, NOW, ledger);
    assert_eq!(result, Err(Refusal::NotTradable));
    let result = exchange.place_request(&mut anna, WOOD, 999, 1000, NOW, ledger);
    assert_eq!(result, Err(Refusal::NoGold));
    let result = exchange.place_request(&mut anna, ItemId::RunicLongbow, 2, 1, NOW, ledger);
    assert_eq!(result, Err(Refusal::WrongNumbers));
    let result = exchange.buy(&mut anna, WOOD, 1, 5000, ledger);
    assert_eq!(result, Err(Refusal::NoGold));
    assert_eq!((anna.inventory.clone(), anna.gold), before);
    assert_eq!(markets.fees(), 0);
    assert!(!markets.exchange.has_changes());
}

/// Numbers that are always the same, but do not look so.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % sides
    }
}

/// How many pieces of each item exist, and the number of each one that does not
/// stack.
fn census(markets: &Markets, people: &[Customer]) -> (BTreeMap<String, u64>, Vec<u128>) {
    let mut counts = BTreeMap::new();
    let mut serials = Vec::new();
    let bags = people.iter().flat_map(|person| person.inventory.items());
    let items = bags.map(|(_, item)| item).chain(markets.exchange.items());
    for item in items {
        *counts.entry(format!("{:?}", item.id)).or_default() += u64::from(item.count);
        if !item.def().stacks() {
            serials.extend(item.serial);
        }
    }
    serials.sort_unstable();
    (counts, serials)
}

#[test]
fn whatever_people_do_nothing_is_created_or_lost() {
    let mut markets = Markets::default();
    let mut dice = Dice(7);
    let mut serial = 0;
    let mut people: Vec<_> = (1..=6)
        .map(|id| {
            let mut items = vec![wood(99), wood(40), Item::stack(ItemId::Iron, 60)];
            for kind in [
                ItemId::RunicLongbow,
                ItemId::RunicLongbow,
                ItemId::RunicSabre,
            ] {
                serial += 1;
                let mut item = Item::new(kind);
                item.serial = Some(serial);
                items.push(item);
            }
            person(id, &items)
        })
        .collect();
    let at_first = census(&markets, &people);
    let gold_at_first: u64 = people.iter().map(|person| person.gold.0).sum();
    let mut now = NOW;
    let mut sales = 0;
    for step in 0..4000 {
        let who = dice.roll(6) as usize;
        let person = &mut people[who];
        person.market = MarketId::ALL[dice.roll(2) as usize];
        let kinds = [WOOD, ItemId::Iron, ItemId::RunicLongbow, ItemId::RunicSabre];
        let kind = kinds[dice.roll(4) as usize];
        let count = if kind.def().stacks() {
            1 + dice.roll(50) as u16
        } else {
            1
        };
        let goods = if kind.def().stacks() {
            Goods::Pieces { kind, count }
        } else {
            Goods::Single {
                slot: dice.roll(8) as u8,
                kind,
            }
        };
        let price = 1 + dice.roll(8) as u32;
        let Markets { exchange, ledger } = &mut markets;
        // Many of these are refused, and must not change anything either.
        let result = match dice.roll(8) {
            0 => exchange.buy(person, kind, count, dice.roll(200), ledger),
            1 => {
                let line = exchange.book(person.market).line(kind, Side::Sell);
                let order = line.map(|order| (order.id, order.price)).last();
                let (id, price) = order.unwrap_or((OrderId(0), 1));
                exchange.buy_single(person, id, price, ledger)
            }
            2 => exchange.sell(person, goods, price, ledger),
            3 | 4 => exchange.place_sale(person, goods, price, now, ledger),
            5 => exchange.place_request(person, kind, count, price, now, ledger),
            6 => {
                let own = exchange.book(person.market).of(person.id).next();
                let id = own.map_or(OrderId(0), |order| order.id);
                exchange.cancel(person, id)
            }
            _ => exchange.collect(person, None),
        };
        if step % 500 == 499 {
            now += 20 * 24 * 60 * 60;
            exchange.end_old(now);
        }
        sales += u32::from(result.is_ok_and(|receipt| receipt.gold > 0));
        for notice in exchange.take_notices() {
            people[notice.person as usize - 1].gold.add(notice.gold);
        }
        let gold: u64 = people.iter().map(|person| person.gold.0).sum();
        let kept = markets.exchange.locked_gold() + markets.fees();
        assert_eq!(gold + kept, gold_at_first, "step {step}");
        assert_eq!(census(&markets, &people), at_first, "step {step}");
    }
    assert!(sales > 100, "only {sales}: this test proves little");

    // What was saved is what was there.
    let orders: Vec<_> = MarketId::ALL
        .into_iter()
        .flat_map(|market| markets.exchange.book(market).iter().cloned())
        .collect();
    let restored = Exchange::restore(orders, Vec::new(), Vec::new());
    assert_eq!(restored.locked_gold(), markets.exchange.locked_gold());
}

/// What arrived to each client.
#[derive(Resource, Default)]
struct Received(Vec<(ClientId, MarketPage)>);

/// A city with somebody at the merchant in the middle, who owns some wood, and
/// somebody at the one near the gate.
fn city() -> (Game, Entity, Entity) {
    let mut game = Game::with_city();
    game.app.init_resource::<Received>().add_systems(
        Update,
        |mut outbox: MessageReader<ToClients<MarketNews>>, mut received: ResMut<Received>| {
            for news in outbox.read() {
                if let SendTargets::Single(client) = news.targets {
                    received.0.push((client, news.message.page.clone()));
                }
            }
        },
    );
    let anna = visitor(&mut game, ANNA, NpcId::Merchant);
    let bruno = visitor(&mut game, BRUNO, NpcId::GateMerchant);
    let mut inventory = Inventory::empty();
    assert!(inventory.add(wood(50)));
    game.set(anna, inventory);
    game.set(bruno, Inventory::empty());
    game.steps(3);
    (game, anna, bruno)
}

fn visitor(game: &mut Game, id: u64, npc: NpcId) -> Entity {
    let city = game.resource::<Map>().city.expect("a city");
    let place = city.place_of(npc).expect("somebody lives there");
    let who = game.guest(id, place + Vec2::X);
    game.set(who, AtCrafter(npc));
    who
}

fn sale(count: u16, price: u32) -> MarketCommand {
    MarketCommand::PlaceSale {
        goods: pieces(count),
        price,
    }
}

fn purchase(count: u16, most: u64) -> MarketCommand {
    MarketCommand::Buy {
        kind: WOOD,
        count,
        most,
    }
}

#[test]
fn two_merchants_open_the_same_market() {
    let (mut game, anna, bruno) = city();
    game.trade(anna, sale(10, 5));
    game.steps(1);
    assert_eq!(game.get::<Gold>(anna), Gold(999));
    game.trade(bruno, purchase(10, 50));
    game.steps(1);
    assert_eq!(game.inventory(bruno).count(WOOD), 10);
    assert_eq!(game.get::<Gold>(bruno), Gold(950));
    // At once, and less the fees: 3% of the market and up to 2% of the merchant.
    let gold = game.get::<Gold>(anna).0 - 999;
    assert!((47..=48).contains(&gold), "{gold}");
}

#[test]
fn from_afar_a_market_does_not_answer() {
    let (mut game, anna, bruno) = city();
    game.trade(anna, sale(10, 5));
    game.steps(1);
    game.place(bruno, START + Vec2::new(-12.0, -12.0));
    game.steps(2);
    assert!(!game.has::<AtCrafter>(bruno), "the window closes");
    game.trade(bruno, purchase(10, 50));
    game.steps(2);
    assert_eq!(game.inventory(bruno).count(WOOD), 0);
    assert_eq!(game.get::<Gold>(bruno), Gold(1000));
    // The market of a crafter is not a market either.
    let crafter = visitor(&mut game, CARLA, NpcId::Crafter);
    game.steps(2);
    game.trade(crafter, purchase(10, 50));
    game.steps(2);
    assert_eq!(game.get::<Gold>(crafter), Gold(1000));
}

#[test]
fn too_many_requests_are_thrown_away() {
    let (mut game, anna, _) = city();
    for _ in 0..MARKET_REQUESTS + 5 {
        game.trade(anna, sale(1, 5));
    }
    game.steps(1);
    assert_eq!(
        game.inventory(anna).count(WOOD),
        50 - MARKET_REQUESTS as u32
    );
    // After a while the market listens again.
    game.seconds(1.0);
    game.trade(anna, sale(1, 5));
    game.steps(1);
    assert_eq!(
        game.inventory(anna).count(WOOD),
        49 - MARKET_REQUESTS as u32
    );
}

#[test]
fn everybody_sees_only_what_they_are_looking_at() {
    let (mut game, anna, bruno) = city();
    let look = MarketCommand::Look {
        kind: Some(WOOD),
        from: 0,
    };
    game.trade(bruno, look);
    game.steps(2);
    game.resource_mut::<Received>().0.clear();
    game.trade(anna, sale(10, 5));
    game.seconds(1.0);
    let client = |game: &Game, who| {
        let controller = game.get::<drago_rules::net::Controller>(who);
        controller.0.expect("someone plays")
    };
    let (anna_is, bruno_is) = (client(&game, anna), client(&game, bruno));
    let of = |who: ClientId| {
        let all = game.resource::<Received>().0.iter();
        all.filter(move |(client, _)| *client == who)
            .map(|(_, page)| page.clone())
            .collect::<Vec<_>>()
    };
    let level = Level {
        price: 5,
        count: 10,
    };
    assert!(
        of(bruno_is)
            .iter()
            .any(|page| { matches!(page, MarketPage::Detail(detail) if detail.asks == [level]) })
    );
    let own_pages = of(anna_is);
    let has = |wanted: fn(&MarketPage) -> bool| own_pages.iter().any(wanted);
    assert!(has(|page| matches!(page, MarketPage::Answer(Ok(_)))));
    assert!(has(|page| {
        matches!(page, MarketPage::Own(own) if own.orders.len() == 1)
    }));
    // She did not open the wood, and her own orders are not for sale to her.
    assert!(!has(|page| matches!(page, MarketPage::Detail(_))));

    // Nothing new, nothing sent.
    game.resource_mut::<Received>().0.clear();
    game.seconds(2.0);
    assert!(game.resource::<Received>().0.is_empty());
}

#[test]
fn who_left_the_world_is_paid_all_the_same() {
    let (mut game, anna, bruno) = city();
    game.trade(anna, sale(10, 5));
    game.steps(1);
    game.app.world_mut().entity_mut(anna).despawn();
    game.trade(bruno, purchase(4, 20));
    game.steps(1);
    let changes = game.resource_mut::<Exchange>().take_changes(|_| ());
    // The smallest possible fee: 3% and something of 20.
    assert_eq!(changes.credits, [(ANNA, 19)]);
    assert_eq!(changes.trades.len(), 1);
    assert_eq!(changes.orders[0].left, 6);
}
