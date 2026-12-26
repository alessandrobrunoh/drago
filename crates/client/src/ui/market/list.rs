//! What can be bought, or what the player has to sell.

use bevy::prelude::*;

use super::{Choice, Field, LEFT_WIDTH, MarketWindow, Tab, View, line, show_card};
use crate::{
    config::BAG_SLOTS,
    items::{
        catalog::ItemId,
        chest::Chest,
        inventory::{Item, Place},
    },
    ui::{
        EDGE, GOLD, MUTED, SLOT, TEXT, button, item_card::tier_color, label, scroll, text_button,
    },
};

/// Width of each of the two columns of prices.
const PRICE_WIDTH: f32 = 84.0;

#[derive(Component)]
pub(super) struct ItemList;

/// A line of the list.
struct Entry {
    choice: Choice,
    name: String,
    /// The real item, for what does not stack.
    item: Option<Item>,
}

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
                let entries = if self.window.tab == Tab::Sell {
                    self.owned()
                } else {
                    self.on_sale()
                };
                if entries.is_empty() {
                    column.spawn(label(self.atlas, "Niente da mostrare", 20.0, MUTED));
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
                        for entry in entries {
                            self.entry(list, entry);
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
            .spawn((line(8.0), Pickable::IGNORE))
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
    fn is_wanted(&self, item: ItemId, name: &str) -> bool {
        let window = self.window;
        window.family.has(item)
            && window.tier.is_none_or(|tier| item.def().tier == Some(tier))
            && name
                .to_lowercase()
                .contains(window.search.trim().to_lowercase().as_str())
    }

    /// Everything that the markets accept, also without orders: somebody may want
    /// to be the first who offers.
    fn on_sale(&self) -> Vec<Entry> {
        ItemId::ALL
            .into_iter()
            .filter(|kind| kind.def().tradable)
            .map(|kind| Entry {
                choice: Choice { kind, slot: None },
                name: kind.def().full_name(),
                item: None,
            })
            .filter(|entry| self.is_wanted(entry.choice.kind, &entry.name))
            .collect()
    }

    /// What is in the bag: a line for each material, and one for each other item.
    fn owned(&self) -> Vec<Entry> {
        let mut entries: Vec<Entry> = Vec::new();
        for slot in 0..BAG_SLOTS {
            let Some(item) = self.inventory.get(Place::Bag(slot), &Chest::default()) else {
                continue;
            };
            let (kind, stacks) = (item.id, item.def().stacks());
            if stacks && entries.iter().any(|entry| entry.choice.kind == kind) {
                continue;
            }
            let name = kind.def().full_name();
            if !self.is_wanted(kind, &name) {
                continue;
            }
            entries.push(Entry {
                choice: Choice {
                    kind,
                    slot: (!stacks).then_some(slot as u8),
                },
                name: if stacks {
                    format!("{name} x{}", self.inventory.count(kind))
                } else {
                    name
                },
                item: (!stacks).then_some(item),
            });
        }
        entries
    }

    fn entry(&self, list: &mut ChildSpawnerCommands, entry: Entry) {
        let Entry { choice, name, item } = entry;
        let def = choice.kind.def();
        let is_chosen = self.window.choice == Some(choice);
        let mut row = list.spawn((
            Node {
                padding: px(2).all(),
                border: px(2).all(),
                ..line(8.0)
            },
            BackgroundColor(SLOT),
            BorderColor::all(if is_chosen { GOLD } else { EDGE }),
        ));
        let ink = match def.tier {
            _ if !def.tradable => MUTED,
            Some(tier) => tier_color(tier),
            None => TEXT,
        };
        row.with_children(|row| {
            self.icon(row, choice.kind);
            row.spawn((
                Node {
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    min_width: px(0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_child(label(self.atlas, name, 20.0, ink));
            if !def.tradable {
                row.spawn(label(self.atlas, "Non si può vendere", 18.0, MUTED));
                return;
            }
            let quotes = &self.received.quotes;
            let quote = quotes.iter().find(|quote| quote.kind == choice.kind);
            let (ask, bid) = quote.map_or((None, None), |quote| (quote.ask, quote.bid));
            for price in [ask, bid] {
                let text = price.map_or("-".to_owned(), |price| price.to_string());
                self.price(row, text, TEXT);
            }
        });
        if let Some(item) = item {
            show_card(&mut row, item);
        }
        if def.tradable {
            button(&mut row, SLOT);
            row.observe(
                move |_: On<PointerClick>, mut window: ResMut<MarketWindow>| {
                    window.choose(Some(choice));
                },
            );
        }
    }
}
