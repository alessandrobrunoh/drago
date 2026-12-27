//! The prices of the chosen item, and what the player pays or receives. The sums
//! follow the same steps as `market::trade`: the server does them again.

use bevy::prelude::*;

use super::{
    Choice, Field, MarketWindow, RIGHT_WIDTH, Tab, View, Way, line, percent_text, show_card,
};
use crate::{
    config::ORDER_PIECES,
    items::{
        catalog::MarketId,
        chest::Chest,
        inventory::{Item, Place},
    },
    market::{
        Detail, Level, MarketCommand, PAGE, Single as SinglePiece,
        book::Side,
        fees::Rate,
        total_of,
        trade::{Goods, order_fee},
    },
    ui::{
        EDGE, GOLD, MUTED, SLOT, TEXT, condition_line::condition_line, gold_text, label,
        rarity_color::rarity_color, scroll, style::Surface, text_button,
    },
};

/// Prices shown on each side. The others are too far from the best one.
const LEVELS_SHOWN: usize = 6;

#[derive(Component)]
pub(super) struct DetailList;

/// Prices that an order at this price meets at once.
fn met(levels: &[Level], side: Side, price: u32) -> &[Level] {
    let end = levels.partition_point(|level| match side {
        Side::Sell => level.price <= price,
        Side::Buy => level.price >= price,
    });
    &levels[..end]
}

/// What happens to who sells at once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Sale {
    /// Pieces that somebody wants.
    count: u16,
    fee: u64,
    received: u64,
    /// Price of the last piece.
    least: u32,
}

impl Sale {
    fn new(bids: &[Level], count: u16, rate: Rate) -> Self {
        let (sold, value) = total_of(bids, count);
        let mut left = u32::from(sold);
        let mut least = 1;
        for level in bids {
            if left == 0 {
                break;
            }
            left = left.saturating_sub(level.count);
            least = level.price;
        }
        let fee = rate.of(value).min(value);
        Self {
            count: sold,
            fee,
            received: value - fee,
            least,
        }
    }
}

/// What happens to who puts something on sale.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct SaleOrder {
    /// Pieces sold at once, to who already offers as much.
    count: u16,
    order_fee: u64,
    /// Fees of the sale, when everything is sold.
    fee: u64,
    received: u64,
    /// Whether the Gold is enough for the order.
    can_pay: bool,
}

impl SaleOrder {
    fn new(
        bids: &[Level],
        market: MarketId,
        rate: Rate,
        count: u16,
        price: u32,
        gold: u64,
    ) -> Self {
        let now = Sale::new(met(bids, Side::Buy, price), count, rate);
        let left = count - now.count;
        let order_fee = if left > 0 {
            order_fee(market, price, left)
        } else {
            0
        };
        // The fee is counted on the whole, like in the order.
        let value = now.fee + now.received + u64::from(price) * u64::from(left);
        let fee = rate.of(value).min(value);
        Self {
            count: now.count,
            order_fee,
            fee,
            received: value - fee,
            can_pay: gold + now.received >= order_fee,
        }
    }
}

/// What happens to who offers a price.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Request {
    /// Pieces bought at once, from who already asks for as much.
    count: u16,
    order_fee: u64,
    /// Gold that leaves the player now, fee included.
    cost: u64,
}

impl Request {
    fn new(asks: &[Level], market: MarketId, count: u16, price: u32) -> Self {
        let (bought, value) = total_of(met(asks, Side::Sell, price), count);
        let left = count - bought;
        let order_fee = if left > 0 {
            order_fee(market, price, left)
        } else {
            0
        };
        Self {
            count: bought,
            order_fee,
            cost: value + u64::from(price) * u64::from(left) + order_fee,
        }
    }
}

impl View<'_> {
    pub(super) fn detail(&self, parent: &mut ChildSpawnerCommands, at: ScrollPosition) {
        parent
            .spawn((
                DetailList,
                Node {
                    width: px(RIGHT_WIDTH),
                    flex_shrink: 0.0,
                    min_height: px(0),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(8),
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
                at,
            ))
            .observe(scroll)
            .with_children(|column| {
                let Some(choice) = self.window.choice else {
                    let text = if self.window.tab == Tab::Sell {
                        "Scegli un oggetto dalla borsa"
                    } else {
                        "Scegli un oggetto dalla lista"
                    };
                    column.spawn(label(self.atlas, text, 20.0, MUTED));
                    return;
                };
                column.spawn(label(self.atlas, choice.kind.def().full_name(), 26.0, GOLD));
                let detail = self.received.detail.as_ref();
                let Some(detail) = detail.filter(|detail| detail.kind == choice.kind) else {
                    column.spawn(label(self.atlas, "Chiedo i prezzi...", 20.0, MUTED));
                    return;
                };
                match self.window.tab {
                    Tab::Sell => self.selling(column, choice, detail),
                    Tab::Request => self.requesting(column, choice, detail),
                    _ => self.buying(column, choice, detail),
                }
            });
    }

    /// What somebody sells already.
    fn buying(&self, column: &mut ChildSpawnerCommands, choice: Choice, detail: &Detail) {
        let kind = choice.kind;
        self.levels(column, detail);
        if !kind.def().stacks() {
            self.singles(column, detail);
            return;
        }
        let count = self.window.count();
        self.quantity(column, None);
        let (found, total) = total_of(&detail.asks, count);
        if found < count {
            self.sum(column, "In vendita ora", found.to_string());
        }
        self.total(column, "Totale", total);
        let can_buy = found > 0 && self.gold.0 >= total;
        self.ask(
            column,
            "Compra subito",
            can_buy.then_some(MarketCommand::Buy {
                kind,
                count: found,
                most: total,
            }),
        );
    }

    /// An order for something that nobody sells, or not at this price.
    fn requesting(&self, column: &mut ChildSpawnerCommands, choice: Choice, detail: &Detail) {
        let kind = choice.kind;
        let stacks = kind.def().stacks();
        let count = if stacks { self.window.count() } else { 1 };
        self.levels(column, detail);
        if stacks {
            self.quantity(column, None);
        }
        self.price_row(column, "Offri a pezzo");
        let price = self.window.price();
        let is_ready = price > 0 && count > 0;
        let request = Request::new(&detail.asks, self.market, count, price);
        if is_ready {
            if request.count > 0 {
                self.sum(column, "Compri subito", request.count.to_string());
            }
            self.sum(column, "Fee dell'ordine", gold_text(request.order_fee));
            self.total(column, "Paghi adesso", request.cost);
        }
        let can_ask = is_ready && self.gold.0 >= request.cost;
        self.ask(
            column,
            "Metti un ordine",
            can_ask.then_some(MarketCommand::PlaceRequest { kind, count, price }),
        );
    }

    fn selling(&self, column: &mut ChildSpawnerCommands, choice: Choice, detail: &Detail) {
        let kind = choice.kind;
        let (goods, count) = match choice.slot {
            Some(slot) => {
                // What was here may be somewhere else now.
                let item = self
                    .inventory
                    .get(Place::Bag(slot.into()), &Chest::default());
                let is_here = item.is_some_and(|item| item.id == kind);
                (Goods::Single { slot, kind }, u16::from(is_here))
            }
            None => {
                let owned = self.inventory.count(kind).min(ORDER_PIECES.into()) as u16;
                let count = self.window.count().min(owned);
                (Goods::Pieces { kind, count }, count)
            }
        };
        self.levels(column, detail);
        if choice.slot.is_none() {
            self.quantity(column, Some(self.inventory.count(kind)));
        }
        if count == 0 {
            let text = "Nella borsa non ce n'è";
            column.spawn(label(self.atlas, text, 20.0, MUTED));
            return;
        }
        self.ways(column);
        let Some(way) = self.window.way else {
            return;
        };
        self.gap(column);
        self.sum(
            column,
            "Fee del mercato",
            percent_text(Rate::of_sales(self.market)),
        );
        self.sum(column, "Fee del mercante", percent_text(self.merchant_rate));
        match way {
            Way::Now => self.sale(column, goods, count, detail),
            Way::Order => self.sale_order(column, goods, count, detail),
        }
    }

    /// Selling now, or waiting for a better price: the player decides.
    fn ways(&self, column: &mut ChildSpawnerCommands) {
        column
            .spawn((line(8.0), Pickable::IGNORE))
            .with_children(|row| {
                for (way, name) in [
                    (Way::Now, "Vendi subito"),
                    (Way::Order, "Ordine di vendita"),
                ] {
                    let is_chosen = self.window.way == Some(way);
                    self.tab_button(row, name, is_chosen).observe(
                        move |_: On<PointerClick>, mut window: ResMut<MarketWindow>| {
                            window.way = Some(way);
                        },
                    );
                }
            });
    }

    /// To who already offers something.
    fn sale(&self, column: &mut ChildSpawnerCommands, goods: Goods, count: u16, detail: &Detail) {
        let sale = Sale::new(&detail.bids, count, self.sale_rate());
        if sale.count == 0 {
            for text in [
                "Nessuno lo vuole comprare adesso.",
                "Puoi mettere un ordine di vendita.",
            ] {
                column.spawn(label(self.atlas, text, 20.0, MUTED));
            }
            return;
        }
        if sale.count < count {
            self.sum(column, "Richiesti ora", sale.count.to_string());
        }
        self.sum(column, "Fee", gold_text(sale.fee));
        self.total(column, "Riceverai", sale.received);
        let goods = match goods {
            Goods::Pieces { kind, .. } => Goods::Pieces {
                kind,
                count: sale.count,
            },
            single => single,
        };
        self.ask(
            column,
            "Conferma la vendita",
            Some(MarketCommand::Sell {
                goods,
                least: sale.least,
            }),
        );
    }

    /// At the price of the player, until somebody buys.
    fn sale_order(
        &self,
        column: &mut ChildSpawnerCommands,
        goods: Goods,
        count: u16,
        detail: &Detail,
    ) {
        self.price_row(column, "Chiedi a pezzo");
        let price = self.window.price();
        let order = SaleOrder::new(
            &detail.bids,
            self.market,
            self.sale_rate(),
            count,
            price.max(1),
            self.gold.0,
        );
        if price > 0 {
            if order.count > 0 {
                self.sum(column, "Venduti subito", order.count.to_string());
            }
            self.sum(
                column,
                "Fee dell'ordine, adesso",
                gold_text(order.order_fee),
            );
            self.sum(column, "Fee della vendita", gold_text(order.fee));
            self.total(column, "Riceverai", order.received);
        }
        self.ask(
            column,
            "Metti in vendita",
            (price > 0 && order.can_pay).then_some(MarketCommand::PlaceSale { goods, price }),
        );
    }

    /// The two sides of the market, from the best price.
    fn levels(&self, column: &mut ChildSpawnerCommands, detail: &Detail) {
        column
            .spawn((
                Node {
                    flex_shrink: 0.0,
                    column_gap: px(20),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|sides| {
                for (title, levels) in [("In vendita", &detail.asks), ("Offerte", &detail.bids)] {
                    sides
                        .spawn((
                            Node {
                                flex_grow: 1.0,
                                flex_basis: px(0),
                                flex_direction: FlexDirection::Column,
                                ..default()
                            },
                            Pickable::IGNORE,
                        ))
                        .with_children(|side| {
                            side.spawn(label(self.atlas, title, 20.0, GOLD));
                            if levels.is_empty() {
                                side.spawn(label(self.atlas, "Nessuno", 18.0, MUTED));
                            }
                            for level in levels.iter().take(LEVELS_SHOWN) {
                                let text = format!("{} a {}", level.count, level.price);
                                side.spawn(label(self.atlas, text, 20.0, TEXT));
                            }
                        });
                }
            });
        let last = detail
            .last_price
            .map_or("nessuno".to_owned(), |price| gold_text(price.into()));
        self.sum(column, "Ultimo prezzo pagato", last);
    }

    /// Who buys something that does not stack chooses which one.
    fn singles(&self, column: &mut ChildSpawnerCommands, detail: &Detail) {
        for single in &detail.singles {
            self.single(column, single);
        }
        let page = PAGE as u32;
        let (from, all) = (detail.from, detail.singles_count);
        if from == 0 && all <= page {
            return;
        }
        column
            .spawn((line(8.0), Pickable::IGNORE))
            .with_children(|row| {
                let last = (from + page).min(all);
                let text = format!("{} - {last} di {all}", (from + 1).min(last));
                row.spawn(label(self.atlas, text, 18.0, MUTED));
                let mut turn = |text: &str, to: u32| {
                    text_button(row, self.atlas, text, SLOT).observe(
                        move |_: On<PointerClick>, mut window: ResMut<MarketWindow>| {
                            window.from = to;
                        },
                    );
                };
                if from > 0 {
                    turn("Indietro", from.saturating_sub(page));
                }
                if last < all {
                    turn("Avanti", from + page);
                }
            });
    }

    fn single(&self, column: &mut ChildSpawnerCommands, single: &SinglePiece) {
        let SinglePiece { order, price, item } = *single;
        column
            .spawn((line(8.0), Pickable::IGNORE))
            .with_children(|row| {
                let mut cell = row.spawn((
                    Node {
                        flex_grow: 1.0,
                        padding: UiRect::axes(px(6), px(2)),
                        border: px(2).all(),
                        ..line(8.0)
                    },
                    BackgroundColor(SLOT),
                    Surface::Trim,
                    BorderColor::all(EDGE),
                ));
                cell.with_children(|cell| {
                    self.icon(cell, item.id);
                    cell.spawn((
                        Node {
                            flex_grow: 1.0,
                            flex_direction: FlexDirection::Column,
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .with_children(|about| {
                        if let Some(condition) = condition_line(&item) {
                            let color = rarity_color(item.rarity);
                            about.spawn(label(self.atlas, condition, 18.0, color));
                        }
                        about.spawn(label(self.atlas, author(&item), 18.0, MUTED));
                    });
                    cell.spawn(label(self.atlas, gold_text(price.into()), 21.0, GOLD));
                });
                show_card(&mut cell, item);
                let can_buy = self.gold.0 >= u64::from(price);
                let command = MarketCommand::BuySingle { order, price };
                self.ask(row, "Compra", can_buy.then_some(command));
            });
    }

    /// The number of pieces, and who sells can take them all.
    fn quantity(&self, column: &mut ChildSpawnerCommands, owned: Option<u32>) {
        column
            .spawn((line(6.0), Pickable::IGNORE))
            .with_children(|row| {
                self.title(row, "Quantità");
                let count = u32::from(self.window.count());
                let mut set = |text: &str, to: u32| {
                    text_button(row, self.atlas, text, SLOT).observe(
                        move |_: On<PointerClick>, mut window: ResMut<MarketWindow>| {
                            window.set_count(to);
                        },
                    );
                };
                set("-10", count.saturating_sub(10));
                set("-", count.saturating_sub(1));
                self.field(row, Field::Count, 64.0);
                let mut set = |text: &str, to: u32| {
                    text_button(row, self.atlas, text, SLOT).observe(
                        move |_: On<PointerClick>, mut window: ResMut<MarketWindow>| {
                            window.set_count(to);
                        },
                    );
                };
                set("+", count + 1);
                // From one, ten more would be a strange number.
                set("+10", if count == 1 { 10 } else { count + 10 });
                if let Some(owned) = owned {
                    set("Tutti", owned);
                }
            });
    }

    fn price_row(&self, column: &mut ChildSpawnerCommands, title: &str) {
        column
            .spawn((line(8.0), Pickable::IGNORE))
            .with_children(|row| {
                self.title(row, title);
                self.field(row, Field::Price, 120.0);
                row.spawn(label(self.atlas, "Gold", 20.0, MUTED));
            });
    }

    fn title(&self, row: &mut ChildSpawnerCommands, text: &str) {
        row.spawn((
            Node {
                flex_grow: 1.0,
                ..default()
            },
            label(self.atlas, text, 20.0, TEXT),
        ));
    }

    /// A number with its name.
    fn sum(&self, column: &mut ChildSpawnerCommands, title: &str, value: String) {
        column
            .spawn((line(8.0), Pickable::IGNORE))
            .with_children(|row| {
                self.title(row, title);
                row.spawn(label(self.atlas, value, 20.0, TEXT));
            });
    }

    fn total(&self, column: &mut ChildSpawnerCommands, title: &str, amount: u64) {
        column
            .spawn((
                Node {
                    padding: UiRect::axes(px(10), px(4)),
                    ..line(8.0)
                },
                BackgroundColor(SLOT),
                Surface::Trim,
                Pickable::IGNORE,
            ))
            .with_children(|row| {
                self.title(row, title);
                row.spawn(label(self.atlas, gold_text(amount), 26.0, GOLD));
            });
    }

    fn gap(&self, column: &mut ChildSpawnerCommands) {
        column.spawn((
            Node {
                height: px(2),
                flex_shrink: 0.0,
                margin: px(4).vertical(),
                ..default()
            },
            BackgroundColor(EDGE),
            Pickable::IGNORE,
        ));
    }
}

/// Who made it, in the lists of single items.
pub(super) fn author(item: &Item) -> String {
    match item.created_by.as_ref().map(|signature| signature.name()) {
        Some(name) if !name.is_empty() => format!("di {name}"),
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BIDS: [Level; 2] = [
        Level {
            price: 10,
            count: 3,
        },
        Level { price: 8, count: 5 },
    ];
    /// 5%.
    const RATE: Rate = Rate(500);

    #[test]
    fn who_sells_at_once_sees_the_price_of_the_last_piece() {
        let sale = Sale::new(&BIDS, 4, RATE);
        assert_eq!((sale.count, sale.least), (4, 8));
        // 38 Gold, and the fee is rounded up.
        assert_eq!((sale.fee, sale.received), (2, 36));
        assert_eq!(Sale::new(&BIDS, 3, RATE).least, 10);
        assert_eq!(Sale::new(&BIDS, 20, RATE).count, 8);
        assert_eq!(Sale::new(&[], 1, RATE).received, 0);
    }

    #[test]
    fn a_sale_pays_the_order_only_for_what_waits() {
        // Three pieces go at once to who offers 10, two wait at 9.
        let order = SaleOrder::new(&BIDS, MarketId::Market, RATE, 5, 9, 0);
        assert_eq!((order.count, order.order_fee), (3, 1));
        assert_eq!((order.fee, order.received), (3, 45));
        // The first sale pays the fee of the order.
        assert!(order.can_pay);
        assert!(!SaleOrder::new(&BIDS, MarketId::Market, RATE, 5, 20, 0).can_pay);
    }

    #[test]
    fn who_offers_pays_the_price_of_who_was_there_first() {
        let asks = [Level { price: 5, count: 2 }, Level { price: 7, count: 9 }];
        let request = Request::new(&asks, MarketId::Market, 4, 6);
        assert_eq!((request.count, request.order_fee), (2, 1));
        // Two at 5, two that wait at 6, and the fee.
        assert_eq!(request.cost, 10 + 12 + 1);
    }
}
