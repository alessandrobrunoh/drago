//! What the others sell, or everything that one can ask for.

use bevy::prelude::*;

use super::{Choice, Field, LEFT_WIDTH, MarketWindow, Tab, View, line};
use crate::{
    items::catalog::ItemId,
    market::Quote,
    ui::{
        EDGE, GOLD, MUTED, SLOT, TEXT, button, item_card::tier_color, label, scroll,
        style::Surface, text_button,
    },
};

/// Width of each of the two columns of prices.
const PRICE_WIDTH: f32 = 84.0;

#[derive(Component)]
pub(super) struct ItemList;

impl View<'_> {
    pub(super) fn items(&self, parent: &mut ChildSpawnerCommands, at: ScrollPosition) {
        parent
            .spawn((
                Node {
                    width: px(LEFT_WIDTH),
                    flex_shrink: 0.0,
                    min_height: px(0),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(6),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|column| {
                self.filters(column);
                self.titles(column);
                let kinds = self.kinds();
                if kinds.is_empty() {
                    let is_empty = !self.received.quotes.iter().any(is_on_sale);
                    let text = if self.window.tab == Tab::Buy && is_empty {
                        "Nessun giocatore vende qualcosa adesso"
                    } else {
                        "Niente da mostrare"
                    };
                    column.spawn(label(self.atlas, text, 20.0, MUTED));
                }
                column
                    .spawn((
                        ItemList,
                        Node {
                            flex_grow: 1.0,
                            min_height: px(0),
                            flex_direction: FlexDirection::Column,
                            row_gap: px(3),
                            overflow: Overflow::scroll_y(),
                            ..default()
                        },
                        at,
                    ))
                    .observe(scroll)
                    .with_children(|list| {
                        for kind in kinds {
                            self.entry(list, kind);
                        }
                    });
            });
    }

    fn filters(&self, parent: &mut ChildSpawnerCommands) {
        parent
            .spawn((line(8.0), Pickable::IGNORE))
            .with_children(|row| {
                row.spawn(label(self.atlas, "Cerca", 20.0, TEXT));
                self.field(row, Field::Search, 150.0);
                let family = format!("Tipo: {}", self.window.family.name());
                text_button(row, self.atlas, &family, SLOT).observe(
                    |_: On<PointerClick>, mut window: ResMut<MarketWindow>| {
                        window.family = window.family.next();
                    },
                );
                let tier = match self.window.tier {
                    Some(tier) => format!("Tier: {tier}"),
                    None => "Tier: tutti".to_owned(),
                };
                text_button(row, self.atlas, &tier, SLOT).observe(
                    |_: On<PointerClick>, mut window: ResMut<MarketWindow>| {
                        window.tier = match window.tier {
                            None => Some(1),
                            Some(3) => None,
                            Some(tier) => Some(tier + 1),
                        };
                    },
                );
            });
    }

    fn titles(&self, parent: &mut ChildSpawnerCommands) {
        parent
            .spawn((
                Node {
                    padding: px(8).horizontal(),
                    ..line(8.0)
                },
                Pickable::IGNORE,
            ))
            .with_children(|row| {
                row.spawn((
                    Node {
                        flex_grow: 1.0,
                        ..default()
                    },
                    label(self.atlas, "Oggetto", 18.0, MUTED),
                ));
                for title in ["Da", "Offerta"] {
                    self.price(row, title.to_owned(), MUTED);
                }
            });
    }

    fn price(&self, row: &mut ChildSpawnerCommands, text: String, color: Color) {
        row.spawn((
            Node {
                width: px(PRICE_WIDTH),
                flex_shrink: 0.0,
                justify_content: JustifyContent::End,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_child(label(self.atlas, text, 20.0, color));
    }

    /// Whether the player wants to see this item.
    fn is_wanted(&self, item: ItemId) -> bool {
        let window = self.window;
        window.family.has(item)
            && window.tier.is_none_or(|tier| item.def().tier == Some(tier))
            && item
                .def()
                .full_name()
                .to_lowercase()
                .contains(window.search.trim().to_lowercase().as_str())
    }

    fn quote(&self, kind: ItemId) -> Option<&Quote> {
        let quotes = &self.received.quotes;
        quotes.iter().find(|quote| quote.kind == kind)
    }

    /// Who buys sees only what another player sells. Who asks for something sees
    /// everything that the markets accept: nobody may be selling it yet.
    fn kinds(&self) -> Vec<ItemId> {
        let is_buying = self.window.tab == Tab::Buy;
        ItemId::ALL
            .into_iter()
            .filter(|kind| kind.def().tradable && self.is_wanted(*kind))
            .filter(|kind| !is_buying || self.quote(*kind).is_some_and(is_on_sale))
            .collect()
    }

    fn entry(&self, list: &mut ChildSpawnerCommands, kind: ItemId) {
        let def = kind.def();
        let choice = Choice { kind, slot: None };
        let is_chosen = self.window.choice == Some(choice);
        let mut row = list.spawn((
            Node {
                padding: UiRect::axes(px(6), px(2)),
                border: px(2).all(),
                ..line(8.0)
            },
            BackgroundColor(SLOT),
            Surface::Trim,
            BorderColor::all(if is_chosen { GOLD } else { EDGE }),
        ));
        let ink = def.tier.map_or(TEXT, tier_color);
        row.with_children(|row| {
            self.icon(row, kind);
            row.spawn((
                Node {
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    min_width: px(0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_child(label(self.atlas, def.full_name(), 20.0, ink));
            let quote = self.quote(kind);
            let (ask, bid) = quote.map_or((None, None), |quote| (quote.ask, quote.bid));
            for price in [ask, bid] {
                let text = price.map_or("-".to_owned(), |price| price.to_string());
                self.price(row, text, if price.is_some() { GOLD } else { MUTED });
            }
        });
        button(&mut row, SLOT);
        row.observe(
            move |_: On<PointerClick>, mut window: ResMut<MarketWindow>| {
                window.choose(Some(choice));
            },
        );
    }
}

/// Whether somebody else sells it.
fn is_on_sale(quote: &Quote) -> bool {
    quote.ask.is_some()
}
