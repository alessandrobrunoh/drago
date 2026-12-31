//! The bag of who sells: a click on an item opens its prices.

use bevy::prelude::*;

use super::{Choice, LEFT_WIDTH, MarketWindow, View, list::ItemList, show_card};
use crate::{
    config::BAG_SLOTS,
    items::{
        chest::Chest,
        inventory::{Item, Place},
    },
    ui::{
        EDGE, INK, SLOT, TEXT, button,
        inventory::{BAG_COLUMNS, SLOT_SIZE, draw_item, grid},
        label, scroll,
        style::INNER,
    },
};

/// A square of the bag, in the window of the market. Nothing can be dragged.
#[derive(Component, Clone, Copy, Debug)]
pub struct BagSlot(pub usize);

impl View<'_> {
    pub(super) fn bag(&self, parent: &mut ChildSpawnerCommands, at: ScrollPosition) {
        parent
            .spawn((
                ItemList,
                Node {
                    width: px(LEFT_WIDTH),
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
                let text = "La tua borsa: clicca ciò che vuoi vendere";
                column.spawn(label(self.atlas, text, 21.0, TEXT));
                column
                    .spawn((grid(BAG_COLUMNS), Pickable::IGNORE))
                    .with_children(|slots| {
                        for index in 0..BAG_SLOTS {
                            let item = self.inventory.get(Place::Bag(index), &Chest::default());
                            self.square(slots, index, item);
                        }
                    });
            });
    }

    fn square(&self, slots: &mut ChildSpawnerCommands, index: usize, item: Option<Item>) {
        // All the pieces of a material are sold together, wherever they are.
        let choice = item.map(|item| Choice {
            kind: item.id,
            slot: (!item.def().stacks()).then_some(index as u8),
        });
        let is_chosen = choice.is_some() && self.window.choice == choice;
        let mut square = slots.spawn((
            BagSlot(index),
            Node {
                width: px(SLOT_SIZE),
                height: px(SLOT_SIZE),
                border: px(3).all(),
                ..default()
            },
            BackgroundColor(SLOT),
            super::Surface::Trim,
            BorderColor::all(if is_chosen { Color::WHITE } else { EDGE }),
        ));
        let (Some(item), Some(choice)) = (item, choice) else {
            return;
        };
        draw_item(&mut square, self.atlas, item);
        // The open one is described by its prices, which the card would cover.
        if !is_chosen {
            show_card(&mut square, item);
        }
        if item.def().tradable {
            button(&mut square, SLOT);
            square.observe(
                move |_: On<PointerClick>, mut window: ResMut<MarketWindow>| {
                    window.choose(Some(choice));
                },
            );
        } else {
            // Its card says that it cannot be sold.
            square.with_child((
                Node {
                    position_type: PositionType::Absolute,
                    width: percent(100),
                    height: percent(100),
                    border_radius: INNER,
                    ..default()
                },
                BackgroundColor(INK.with_alpha(0.7)),
                Pickable::IGNORE,
            ));
        }
    }
}
