//! The markets: orders of people who may not be playing, and what they pay.
//!
//! All the orders are in the memory of the server, which answers one request at a
//! time: two people cannot buy the same thing. Who looks at a market receives
//! only what is on the screen. Who stands there has
//! [`AtCrafter`](crate::items::crafting::AtCrafter), as with the crafters.

pub mod book;
pub mod fees;
mod show;
pub mod trade;

use std::time::Duration;

use bevy::{
    ecs::message::MessageCursor, platform::collections::HashMap, prelude::*,
    time::common_conditions::on_timer,
};
use bevy_replicon::prelude::*;
use serde::{Deserialize, Serialize};
use web_time::{SystemTime, UNIX_EPOCH};

use crate::{
    GameSet,
    actors::Player,
    config::MARKET_REQUESTS,
    gold::{Gold, Ledger},
    items::{
        catalog::{ItemId, NpcId},
        inventory::{Inventory, Item},
    },
    social::{find, tell},
    world::grid::Map,
};
pub use show::PAGE;

use book::{OrderId, Side};
use fees::Rate;
use show::Visit;
use trade::{Customer, Event, Exchange, Goods, Notice, Receipt, Refusal};

/// Time between two searches for orders that lasted too long.
const END_EVERY: Duration = Duration::from_secs(60);

/// What a person asks at a market. On a server it can contain anything, so every
/// value is checked.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MarketCommand {
    /// Opens an item, or none, with its single pieces from this one on.
    Look {
        kind: Option<ItemId>,
        from: u32,
    },
    /// Buys a material for this sum at most.
    Buy {
        kind: ItemId,
        count: u16,
        most: u64,
    },
    /// Buys the item of an order at the price that was shown.
    BuySingle {
        order: OrderId,
        price: u32,
    },
    /// Sells at once, down to this price.
    Sell {
        goods: Goods,
        least: u32,
    },
    PlaceSale {
        goods: Goods,
        price: u32,
    },
    PlaceRequest {
        kind: ItemId,
        count: u16,
        price: u32,
    },
    Cancel(OrderId),
    /// The thing to collect at this place of the list, or everything.
    Collect(Option<(u8, ItemId)>),
}

/// Best prices of an item, without the orders of who looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Quote {
    pub kind: ItemId,
    /// The lowest at which it is sold.
    pub ask: Option<u32>,
    /// The highest that somebody offers.
    pub bid: Option<u32>,
}

/// Pieces at the same price.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Level {
    pub price: u32,
    pub count: u32,
}

/// An item on sale with its own creator and spells.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Single {
    pub order: OrderId,
    pub price: u32,
    pub item: Item,
}

/// Everything about one item, without the orders of who looks.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Detail {
    pub kind: ItemId,
    /// From the best price, like [`Self::bids`].
    pub asks: Vec<Level>,
    pub bids: Vec<Level>,
    pub last_price: Option<u32>,
    /// A page of what is sold one by one. Always empty for the materials.
    pub singles: Vec<Single>,
    /// Place of the first one, and how many there are in all.
    pub from: u32,
    pub singles_count: u32,
}

/// An order of who looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnOrder {
    pub id: OrderId,
    pub side: Side,
    pub kind: ItemId,
    pub price: u32,
    pub left: u16,
    /// What is sold, when it is sold one by one.
    pub item: Option<Item>,
    /// Hours before it ends, rounded up.
    pub hours: u16,
}

/// Orders and things to collect of who looks.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Own {
    pub orders: Vec<OwnOrder>,
    pub stored: Vec<Item>,
}

/// Something new to show.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MarketPage {
    /// Only the items that have an order.
    Quotes(Vec<Quote>),
    Detail(Detail),
    Own(Own),
    /// How the last request went.
    Answer(Result<Receipt, Refusal>),
}

/// Sent only to who is at a market.
#[derive(Message, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarketNews {
    /// Who the person was talking to: what comes from the last one is old.
    pub npc: NpcId,
    pub page: MarketPage,
}

/// What this many pieces cost, or give, from the best price on. Fewer when there
/// are not enough.
pub fn total_of(levels: &[Level], count: u16) -> (u16, u64) {
    let mut left = u32::from(count);
    let mut total = 0;
    for level in levels {
        let pieces = left.min(level.count);
        left -= pieces;
        total += u64::from(pieces) * u64::from(level.price);
    }
    (count - left as u16, total)
}

pub(crate) struct MarketPlugin;

impl Plugin for MarketPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Exchange>().add_systems(
            FixedUpdate,
            (
                (
                    end_old_orders.run_if(on_timer(END_EVERY)),
                    answer_requests,
                    pay.run_if(|exchange: Res<Exchange>| exchange.has_notices()),
                )
                    .chain()
                    .in_set(GameSet::World),
                show::show_markets
                    .in_set(GameSet::Loot)
                    .after(crate::items::crafting::close_when_far),
            ),
        );
    }
}

/// Seconds from 1970: the orders get old even while the server is off.
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_secs())
}

fn end_old_orders(mut exchange: ResMut<Exchange>) {
    exchange.bypass_change_detection().end_old(now());
}

fn answer_requests(
    world: &mut World,
    mut cursor: Local<MessageCursor<FromClient<MarketCommand>>>,
    mut counts: Local<HashMap<ClientId, usize>>,
) {
    let inbox = world.resource::<Messages<FromClient<MarketCommand>>>();
    if cursor.is_empty(inbox) {
        return;
    }
    counts.clear();
    let requests: Vec<_> = cursor
        .read(inbox)
        .filter(|request| {
            let count = counts.entry(request.client_id).or_default();
            *count += 1;
            *count <= MARKET_REQUESTS
        })
        .cloned()
        .collect();
    for FromClient { client_id, message } in requests {
        if let Some(player) = find(world, |_, controller| controller.0 == Some(client_id)) {
            answer(world, player, client_id, message);
        }
    }
}

fn answer(world: &mut World, player: Entity, client: ClientId, command: MarketCommand) {
    let seconds = world.resource::<Time>().elapsed_secs();
    // Only who is next to a merchant has it.
    let Some(mut visit) = world.get_mut::<Visit>(player) else {
        return;
    };
    if !visit.may_ask(seconds) {
        return;
    }
    if let MarketCommand::Look { kind, from } = command {
        visit.look(kind, from);
        return;
    }
    let npc = visit.npc;
    let Some(mut customer) = customer(world, player, npc) else {
        return;
    };
    let result = world.resource_scope(|world, mut exchange: Mut<Exchange>| {
        let mut ledger = *world.resource::<Ledger>();
        let result = serve(&mut exchange, &mut customer, command, &mut ledger);
        world.resource_mut::<Ledger>().set_if_neq(ledger);
        result
    });
    if result.is_ok() {
        if let Some(mut inventory) = world.get_mut::<Inventory>(player) {
            inventory.set_if_neq(customer.inventory);
        }
        if let Some(mut gold) = world.get_mut::<Gold>(player) {
            gold.set_if_neq(customer.gold);
        }
    }
    if let Some(mut visit) = world.get_mut::<Visit>(player) {
        visit.hurry();
    }
    world.write_message(ToClients {
        targets: SendTargets::Single(client),
        message: MarketNews {
            npc,
            page: MarketPage::Answer(result),
        },
    });
}

fn customer(world: &World, player: Entity, npc: NpcId) -> Option<Customer> {
    let market = npc.def().opens?;
    let city = world.resource::<Map>().city?;
    Some(Customer {
        id: world.get::<Player>(player)?.id,
        market,
        rate: Rate::of_sales(market) + Rate::of_merchant(&city, npc),
        inventory: world.get::<Inventory>(player)?.clone(),
        gold: *world.get::<Gold>(player)?,
    })
}

fn serve(
    exchange: &mut Exchange,
    who: &mut Customer,
    command: MarketCommand,
    ledger: &mut Ledger,
) -> Result<Receipt, Refusal> {
    match command {
        MarketCommand::Look { .. } => Ok(Receipt::default()),
        MarketCommand::Buy { kind, count, most } => exchange.buy(who, kind, count, most, ledger),
        MarketCommand::BuySingle { order, price } => exchange.buy_single(who, order, price, ledger),
        MarketCommand::Sell { goods, least } => exchange.sell(who, goods, least, ledger),
        MarketCommand::PlaceSale { goods, price } => {
            exchange.place_sale(who, goods, price, now(), ledger)
        }
        MarketCommand::PlaceRequest { kind, count, price } => {
            exchange.place_request(who, kind, count, price, now(), ledger)
        }
        MarketCommand::Cancel(order) => exchange.cancel(who, order),
        MarketCommand::Collect(what) => exchange.collect(who, what),
    }
}

/// Gives the Gold of the sales, in the same step in which they happened. Who is
/// not in the world is left to who saves the characters.
fn pay(world: &mut World) {
    let notices = world.resource_mut::<Exchange>().take_notices();
    for notice in notices {
        let Some(player) = present(world, notice.person) else {
            if notice.gold > 0 {
                let mut exchange = world.resource_mut::<Exchange>();
                exchange.credit(notice.person, notice.gold);
            }
            continue;
        };
        if notice.gold > 0
            && let Some(mut gold) = world.get_mut::<Gold>(player)
        {
            gold.add(notice.gold);
        }
        tell(world, player, words(&notice));
    }
}

/// With or without a person who plays it.
fn present(world: &mut World, id: u64) -> Option<Entity> {
    world
        .query::<(Entity, &Player)>()
        .iter(world)
        .find(|(_, player)| player.id == id)
        .map(|(entity, _)| entity)
}

fn words(notice: &Notice) -> String {
    let market = notice.market.def().name;
    let name = notice.kind.def().full_name();
    let what = match notice.count {
        1 => name,
        count => format!("{name} x{count}"),
    };
    match notice.event {
        Event::Sold => format!("{market}: hai venduto {what}, +{} Gold", notice.gold),
        Event::Bought => format!("{market}: hai comprato {what}, è nei tuoi Ritiri"),
        Event::Ended if notice.gold > 0 => {
            format!(
                "{market}: l'ordine per {what} è scaduto, +{} Gold",
                notice.gold
            )
        }
        Event::Ended => format!("{market}: la vendita di {what} è scaduta, è nei tuoi Ritiri"),
    }
}
