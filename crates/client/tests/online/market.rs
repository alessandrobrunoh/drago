//! The markets with more than one person, and with who is not playing.

use bevy::prelude::*;
use drago_client::{
    actors::player::PlayerCommand,
    config::START_GOLD,
    gold::Gold,
    items::{
        catalog::{ItemId, MarketId, NpcId},
        chest::Chest,
        crafting::AtCrafter,
        inventory::{Inventory, Item, Place},
    },
    market::{
        MarketCommand, MarketPage,
        trade::{Exchange, Goods, Refusal},
    },
    online::Entrance,
    world::grid::Map,
};

use crate::{
    network::{Network, START, find},
    postgres::Database,
    saves::{close, enter, serve_in_city},
};

const WOOD: ItemId = ItemId::LightWood;

/// Next to a merchant, and then at the market.
fn go_to_market(net: &mut Network, person: usize, npc: NpcId) {
    let id = net.people[person].own_id();
    let city = net.server.world().resource::<Map>().city.expect("a city");
    let place = city.place_of(npc).expect("somebody lives there");
    net.place(id, place.move_towards(START, 1.2));
    net.people[person].order(PlayerCommand::Talk(npc));
    net.until("the market opens", |net| {
        let me = net.people[person].me().unwrap();
        net.people[person].get::<AtCrafter>(me) == Some(&AtCrafter(npc))
    });
}

fn give(net: &mut Network, id: u64, item: Item) {
    let player = find(&mut net.server, id).expect("in the world");
    let mut bag = net.server.world_mut().get_mut::<Inventory>(player).unwrap();
    assert!(bag.add(item));
}

/// Waits for one more answer than before.
fn ask(net: &mut Network, person: usize, command: MarketCommand) {
    let before = net.people[person].answers().len();
    net.people[person].trade(command);
    net.until("the market answers", |net| {
        net.people[person].answers().len() > before
    });
}

fn sale(goods: Goods, price: u32) -> MarketCommand {
    MarketCommand::PlaceSale { goods, price }
}

/// Slot of the bag where something is.
fn slot_of(net: &mut Network, id: u64, kind: ItemId) -> u8 {
    let bag = net.on_server::<Inventory>(id).unwrap();
    let is_there = |slot: &u8| {
        let item = bag.get(Place::Bag(usize::from(*slot)), &Chest::default());
        item.is_some_and(|item| item.id == kind)
    };
    (0..24).find(is_there).expect("in the bag")
}

#[test]
fn two_people_cannot_buy_the_same_bow() {
    let mut net = Network::in_city();
    let seller = net.join(1, START);
    let buyers = [2, 3].map(|id| net.join(id, START));
    go_to_market(&mut net, seller, NpcId::Merchant);
    go_to_market(&mut net, buyers[0], NpcId::Merchant);
    go_to_market(&mut net, buyers[1], NpcId::GateMerchant);
    give(&mut net, 1, Item::new(ItemId::RunicRecurve2));
    let slot = slot_of(&mut net, 1, ItemId::RunicRecurve2);
    let kind = ItemId::RunicRecurve2;
    ask(&mut net, seller, sale(Goods::Single { slot, kind }, 200));

    // Both open the bow and see the same one.
    for person in buyers {
        net.people[person].trade(MarketCommand::Look {
            kind: Some(kind),
            from: 0,
        });
    }
    let mut seen = Vec::new();
    for person in buyers {
        net.until("the bow is on the screen", |net| {
            let mut singles = net.people[person]
                .pages()
                .iter()
                .filter_map(|page| match page {
                    MarketPage::Detail(detail) => detail.singles.first().copied(),
                    _ => None,
                });
            let last = singles.next_back();
            seen.extend(last);
            last.is_some()
        });
    }
    let (order, price) = (seen[0].order, seen[0].price);
    for person in buyers {
        net.people[person].trade(MarketCommand::BuySingle { order, price });
    }
    net.until("both have an answer", |net| {
        buyers
            .iter()
            .all(|person| !net.people[*person].answers().is_empty())
    });
    let answers = buyers.map(|person| net.people[person].answers()[0]);
    assert_eq!(answers.iter().filter(|answer| answer.is_ok()).count(), 1);
    assert!(answers.contains(&Err(Refusal::Gone)), "{answers:?}");
    let bows = |id| net.on_server::<Inventory>(id).unwrap().count(kind);
    assert_eq!([1, 2, 3].map(bows).iter().sum::<u32>(), 1);
    let gold = |id| net.on_server::<Gold>(id).unwrap().0;
    let spent = [2, 3].map(gold).map(|gold| START_GOLD - gold);
    assert_eq!(spent.iter().sum::<u64>(), 200);
}

#[test]
fn false_requests_change_nothing() {
    let mut net = Network::in_city();
    let anna = net.join(1, START);
    let bruno = net.join(2, START);
    go_to_market(&mut net, anna, NpcId::Merchant);
    give(&mut net, 1, Item::stack(WOOD, 20));
    let goods = Goods::Pieces {
        kind: WOOD,
        count: 20,
    };
    ask(&mut net, anna, sale(goods, 5));

    // From afar nobody even answers.
    let buy = MarketCommand::Buy {
        kind: WOOD,
        count: 20,
        most: 100,
    };
    net.people[bruno].trade(buy);
    net.seconds(0.5);
    assert!(net.people[bruno].pages().is_empty());

    go_to_market(&mut net, bruno, NpcId::Merchant);
    let order = net.server.world().resource::<Exchange>();
    let order = order.book(MarketId::Market).of(1).next().unwrap().id;
    for (request, refusal) in [
        // Less than what it costs.
        (
            MarketCommand::Buy {
                kind: WOOD,
                count: 20,
                most: 4,
            },
            Refusal::Gone,
        ),
        // More Gold than he has.
        (
            MarketCommand::Buy {
                kind: WOOD,
                count: 20,
                most: u64::MAX,
            },
            Refusal::NoGold,
        ),
        // Wood is not bought from a single order, and not at this price.
        (MarketCommand::BuySingle { order, price: 1 }, Refusal::Gone),
        // An order of somebody else, and wood that he does not have.
        (MarketCommand::Cancel(order), Refusal::Gone),
        (sale(goods, 5), Refusal::NoItem),
        (MarketCommand::Collect(None), Refusal::Gone),
    ] {
        ask(&mut net, bruno, request);
        let answers = net.people[bruno].answers();
        assert_eq!(answers.last(), Some(&Err(refusal)), "{request:?}");
    }
    assert_eq!(net.on_server::<Gold>(2), Some(Gold(START_GOLD)));
    assert_eq!(net.on_server::<Inventory>(2).unwrap().count(WOOD), 0);
    let exchange = net.server.world().resource::<Exchange>();
    assert_eq!(exchange.items().map(|item| item.count).sum::<u8>(), 20);
}

#[test]
fn who_sold_is_told_and_paid_at_once() {
    let mut net = Network::in_city();
    let anna = net.join(1, START);
    let bruno = net.join(2, START);
    go_to_market(&mut net, anna, NpcId::Merchant);
    go_to_market(&mut net, bruno, NpcId::GateMerchant);
    give(&mut net, 1, Item::stack(WOOD, 20));
    let goods = Goods::Pieces {
        kind: WOOD,
        count: 20,
    };
    ask(&mut net, anna, sale(goods, 5));
    let after_order = net.on_server::<Gold>(1).unwrap();
    let buy = MarketCommand::Buy {
        kind: WOOD,
        count: 20,
        most: 100,
    };
    ask(&mut net, bruno, buy);
    net.until("Anna reads it and sees her Gold", |net| {
        let me = net.people[anna].me().unwrap();
        let gold = *net.people[anna].get::<Gold>(me).unwrap();
        net.people[anna].heard("hai venduto Legno chiaro x20") == 1 && gold.0 >= after_order.0 + 95
    });
}

#[test]
fn who_is_not_playing_is_paid_all_the_same() {
    let database = Database::new();
    let mut net = serve_in_city(&database);
    let anna = enter(&mut net, Entrance::Register, "Anna");
    let id = net.people[anna].own_id();
    let bruno = enter(&mut net, Entrance::Register, "Bruno");
    let bruno_id = net.people[bruno].own_id();
    go_to_market(&mut net, bruno, NpcId::GateMerchant);
    go_to_market(&mut net, anna, NpcId::Merchant);
    give(&mut net, id, Item::stack(WOOD, 40));
    let goods = |count| Goods::Pieces { kind: WOOD, count };
    ask(&mut net, anna, sale(goods(40), 5));
    let left_with = net.on_server::<Gold>(id).unwrap().0;
    net.people.remove(anna);
    let bruno = 0;
    net.until("Anna is out of the world", |net| {
        find(&mut net.server, id).is_none()
    });

    let buy = |count: u16| MarketCommand::Buy {
        kind: WOOD,
        count,
        most: u64::from(count) * 5,
    };
    ask(&mut net, bruno, buy(20));
    // The next part is bought while she enters: she must have both.
    net.people[bruno].trade(buy(10));
    let anna = enter(&mut net, Entrance::Login, "Anna");
    net.until("the second part is sold", |net| {
        net.on_server::<Inventory>(bruno_id).unwrap().count(WOOD) == 30
    });
    net.seconds(0.3);
    let gold = net.on_server::<Gold>(id).unwrap().0;
    // Thirty pieces at 5, less a fee between 3% and 5%.
    let expected = left_with + 142..=left_with + 146;
    assert!(expected.contains(&gold), "{gold} after {left_with}");
    let me = net.people[anna].me().unwrap();
    assert_eq!(net.people[anna].get::<Gold>(me).unwrap().0, gold);
    close(net);

    // After a restart the rest is still on sale, and nobody is paid again.
    let mut net = serve_in_city(&database);
    let exchange = net.server.world().resource::<Exchange>();
    let left: u32 = exchange.items().map(|item| u32::from(item.count)).sum();
    assert_eq!(left, 10);
    enter(&mut net, Entrance::Login, "Anna");
    assert_eq!(net.on_server::<Gold>(id).unwrap().0, gold);
    enter(&mut net, Entrance::Login, "Bruno");
    let bag = net.on_server::<Inventory>(bruno_id).unwrap();
    assert_eq!(bag.count(WOOD), 30);
}
