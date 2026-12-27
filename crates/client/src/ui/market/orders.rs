//! What the player has at the market: orders that wait, and things to collect.

use bevy::prelude::*;

use super::{View, detail::author, line, list::ItemList, show_card};
use crate::{
    config::ORDER_PLACES,
    items::{catalog::ItemId, inventory::Item},
    market::{MarketCommand, OwnOrder, book::Side},
    ui::{
        EDGE, MUTED, SLOT, TEXT, condition_line::condition_line, gold_text, label,
        rarity_color::rarity_color, scroll,
    },
};

/// The part of a line that shows the card. The card never covers it.
const CELL_WIDTH: f32 = 520.0;

impl View<'_> {
    pub(super) fn own_orders(&self, parent: &mut ChildSpawnerCommands, at: ScrollPosition) {
        let own = &self.received.own;
        self.rows(parent, at, |rows| {
            let used = own.orders.len() + own.stored.len();
            let text = format!("Posti usati, con i ritiri: {used} di {ORDER_PLACES}");
            rows.spawn(label(self.atlas, text, 20.0, MUTED));
            for order in &own.orders {
                self.order(rows, order);
            }
        });
    }

    pub(super) fn stored(&self, parent: &mut ChildSpawnerCommands, at: ScrollPosition) {
        let stored = &self.received.own.stored;
        self.rows(parent, at, |rows| {
            if stored.is_empty() {
                rows.spawn(label(self.atlas, "Niente da ritirare", 20.0, MUTED));
                return;
            }
            rows.spawn((line(8.0), Pickable::IGNORE))
                .with_children(|row| {
                    self.ask(row, "Ritira tutto", Some(MarketCommand::Collect(None)));
                });
            for (place, item) in stored.iter().enumerate() {
                let name = item.def().full_name();
                let (text, shown) = if item.def().stacks() {
                    (format!("{name} x{}", item.count), None)
                } else {
                    (name, Some(*item))
                };
                let what = u8::try_from(place).ok().map(|place| (place, item.id));
                rows.spawn((line(10.0), Pickable::IGNORE))
                    .with_children(|row| {
                        self.cell(row, item.id, text, author(item), shown);
                        // Beyond this number only "everything" works.
                        let command = what.map(|what| MarketCommand::Collect(Some(what)));
                        self.ask(row, "Ritira", command);
                    });
            }
        });
    }

    fn rows(
        &self,
        parent: &mut ChildSpawnerCommands,
        at: ScrollPosition,
        fill: impl FnOnce(&mut ChildSpawnerCommands),
    ) {
        parent
            .spawn((
                ItemList,
                Node {
                    width: px(super::LEFT_WIDTH + super::RIGHT_WIDTH + 10.0),
                    min_height: px(0),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(4),
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
                at,
            ))
            .observe(scroll)
            .with_children(fill);
    }

    fn order(&self, rows: &mut ChildSpawnerCommands, order: &OwnOrder) {
        let verb = match order.side {
            Side::Sell => "Vendi",
            Side::Buy => "Compri",
        };
        let name = order.kind.def().full_name();
        let text = if order.kind.def().stacks() {
            format!(
                "{verb} {name} x{} a {}",
                order.left,
                gold_text(order.price.into())
            )
        } else {
            format!("{verb} {name} a {}", gold_text(order.price.into()))
        };
        let end = match order.hours {
            hours @ ..48 => format!("scade tra {hours} ore"),
            hours => format!("scade tra {} giorni", hours / 24),
        };
        rows.spawn((line(10.0), Pickable::IGNORE))
            .with_children(|row| {
                self.cell(row, order.kind, text, end, order.item);
                self.ask(row, "Annulla", Some(MarketCommand::Cancel(order.id)));
            });
    }

    fn cell(
        &self,
        row: &mut ChildSpawnerCommands,
        kind: ItemId,
        text: String,
        note: String,
        item: Option<Item>,
    ) {
        let mut cell = row.spawn((
            Node {
                width: px(CELL_WIDTH),
                padding: UiRect::axes(px(6), px(2)),
                border: px(2).all(),
                ..line(8.0)
            },
            BackgroundColor(SLOT),
            super::Surface::Trim,
            BorderColor::all(EDGE),
        ));
        cell.with_children(|cell| {
            self.icon(cell, kind);
            cell.spawn((
                Node {
                    flex_grow: 1.0,
                    flex_direction: FlexDirection::Column,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|about| {
                about.spawn(label(self.atlas, text, 20.0, TEXT));
                if let Some(item) = item
                    && let Some(condition) = condition_line(&item)
                {
                    let color = rarity_color(item.rarity);
                    about.spawn(label(self.atlas, condition, 18.0, color));
                }
            });
            cell.spawn(label(self.atlas, note, 18.0, MUTED));
        });
        if let Some(item) = item {
            show_card(&mut cell, item);
        }
    }
}
