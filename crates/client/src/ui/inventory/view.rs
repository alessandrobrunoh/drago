//! What the windows show.

use bevy::prelude::*;

use super::{
    InventoryWindow, ItemSlot, close,
    hands::{Hands, click_slot, drop_on_slot, paint_on_out, paint_on_over, start_drag},
};
use crate::{
    actors::{Speed, player::PlayerCommand},
    combat::{
        damage::{Health, Power},
        spells::SpellId,
    },
    config::{BAG_SLOTS, CHEST_SLOTS},
    items::{
        catalog::{ItemDef, ItemSpells, Slot},
        chest::Chest,
        inventory::{Inventory, Item, Place},
    },
    render::atlas::{Atlas, Sheet, item_icon, spell_icon},
    ui::{EDGE, GOLD, ICON, INK, MUTED, SLOT, TEXT, label, panel},
};

const SLOT_SIZE: f32 = ICON + 6.0;

const GAP: f32 = 5.0;

const BAG_COLUMNS: usize = 6;

const CHEST_COLUMNS: usize = 3;

/// What is needed to draw the windows.
pub(super) struct View<'a> {
    pub(super) atlas: &'a Atlas,
    pub(super) inventory: &'a Inventory,
    pub(super) chest: &'a Chest,
    pub(super) selected: Option<Place>,
}

fn grid(columns: usize) -> Node {
    Node {
        display: Display::Grid,
        grid_template_columns: RepeatedGridTrack::px(columns, SLOT_SIZE),
        column_gap: px(GAP),
        row_gap: px(GAP),
        ..default()
    }
}

impl View<'_> {
    pub(super) fn chest(&self, parent: &mut ChildSpawnerCommands) {
        parent.spawn(panel(Node::default())).with_children(|panel| {
            self.header(panel, "Cassa del drago");
            panel
                .spawn((grid(CHEST_COLUMNS), Pickable::IGNORE))
                .with_children(|slots| {
                    for index in 0..CHEST_SLOTS {
                        self.slot(slots, Place::Chest(index));
                    }
                });
            panel.spawn(label(
                self.atlas,
                "Trascina gli oggetti\nnell'inventario",
                20.0,
                MUTED,
            ));
        });
    }

    pub(super) fn inventory(
        &self,
        parent: &mut ChildSpawnerCommands,
        (health, power, speed): (&Health, &Power, &Speed),
    ) {
        parent.spawn(panel(Node::default())).with_children(|panel| {
            self.header(panel, "Inventario");
            panel
                .spawn((
                    Node {
                        column_gap: px(20),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|top| {
                    top.spawn((
                        Node {
                            column_gap: px(GAP),
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .with_children(|worn| {
                        for slot in Slot::ALL {
                            worn.spawn((
                                Node {
                                    // A long name does not move the squares.
                                    width: px(SLOT_SIZE),
                                    flex_direction: FlexDirection::Column,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                Pickable::IGNORE,
                            ))
                            .with_children(|column| {
                                self.slot(column, Place::Equipped(slot));
                                column.spawn((
                                    label(self.atlas, slot.name(), 17.0, MUTED),
                                    TextLayout::no_wrap(),
                                ));
                            });
                        }
                    });
                    top.spawn(label(
                        self.atlas,
                        format!(
                            "Vita {:.0}\nPotenza {:.0}%\nVelocità {:.1}",
                            health.max,
                            power.0 * 100.0,
                            speed.0
                        )
                        .replace('.', ","),
                        19.0,
                        TEXT,
                    ));
                });
            panel
                .spawn((grid(BAG_COLUMNS), Pickable::IGNORE))
                .with_children(|slots| {
                    for index in 0..BAG_SLOTS {
                        self.slot(slots, Place::Bag(index));
                    }
                });
            panel.spawn(label(
                self.atlas,
                "Clic: scheda    Trascina: sposta    Clic destro: indossa",
                18.0,
                MUTED,
            ));
        });
    }

    fn header(&self, parent: &mut ChildSpawnerCommands, title: &str) {
        parent
            .spawn((
                Node {
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    column_gap: px(16),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|header| {
                header.spawn(label(self.atlas, title, 30.0, GOLD));
                header
                    .spawn((
                        Node {
                            width: px(28),
                            height: px(28),
                            border: px(2).all(),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        BackgroundColor(SLOT),
                        BorderColor::all(EDGE),
                    ))
                    .with_child(label(self.atlas, "X", 22.0, TEXT))
                    .observe(
                        |_: On<PointerClick>,
                         mut window: ResMut<InventoryWindow>,
                         mut orders: MessageWriter<PlayerCommand>| {
                            close(&mut window, &mut orders)
                        },
                    );
            });
    }

    fn slot(&self, parent: &mut ChildSpawnerCommands, place: Place) {
        let item = self.inventory.get(place, self.chest);
        let border = if self.selected == Some(place) && item.is_some() {
            GOLD
        } else {
            EDGE
        };
        let mut slot = parent.spawn((
            ItemSlot(place),
            Node {
                width: px(SLOT_SIZE),
                height: px(SLOT_SIZE),
                border: px(3).all(),
                ..default()
            },
            BackgroundColor(SLOT),
            BorderColor::all(border),
        ));
        if let Some(item) = item {
            slot.with_child((
                icon_node(),
                self.atlas.picture(Sheet::Effects, item_icon(item.id)),
                Pickable::IGNORE,
            ));
        }
        slot.observe(paint_on_over)
            .observe(paint_on_out)
            .observe(click_slot)
            .observe(start_drag)
            .observe(drop_on_slot);
    }

    pub(super) fn details(&self, parent: &mut ChildSpawnerCommands) {
        let Some((place, item)) = self
            .selected
            .and_then(|place| Some((place, self.inventory.get(place, self.chest)?)))
        else {
            return;
        };
        let def = item.def();
        parent
            .spawn(panel(Node {
                width: px(312),
                ..default()
            }))
            .with_children(|panel| {
                panel.spawn(label(self.atlas, def.name, 30.0, GOLD));
                let stats = [def.slot.name().to_owned(), stats(def)].join("  ");
                panel.spawn(label(self.atlas, stats, 20.0, TEXT));
                match def.spells {
                    ItemSpells::None => {}
                    ItemSpells::All(spells) => {
                        for (spell, key) in spells.into_iter().zip(["Q", "W", "E"]) {
                            self.spell(panel, spell, key, None);
                        }
                    }
                    ItemSpells::One(spells) => {
                        let hint = match place {
                            Place::Chest(_) => "Prendilo per scegliere la spell",
                            _ => "Scegli una spell",
                        };
                        panel.spawn(label(self.atlas, hint, 19.0, MUTED));
                        let key = match def.slot {
                            Slot::Helmet => "R",
                            Slot::Armor => "D",
                            _ => "F",
                        };
                        for (index, spell) in spells.into_iter().enumerate() {
                            let choice = Choice { place, item, index };
                            self.spell(panel, spell, key, Some(choice));
                        }
                    }
                }
            });
    }

    fn spell(
        &self,
        parent: &mut ChildSpawnerCommands,
        spell: SpellId,
        key: &str,
        choice: Option<Choice>,
    ) {
        let is_chosen = choice.is_none_or(|choice| choice.item.choice() == choice.index);
        let (back, border) = match (choice, is_chosen) {
            (Some(_), true) => (SLOT, GOLD),
            (Some(_), false) => (INK, EDGE),
            (None, _) => (Color::NONE, Color::NONE),
        };
        let mut card = parent.spawn((
            Node {
                column_gap: px(10),
                padding: px(6).all(),
                border: px(2).all(),
                ..default()
            },
            BackgroundColor(back),
            BorderColor::all(border),
        ));
        card.with_children(|card| {
            card.spawn((
                Node {
                    flex_shrink: 0.0,
                    ..icon_node()
                },
                self.atlas.picture(Sheet::Effects, spell_icon(spell)),
                Pickable::IGNORE,
            ));
            card.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|text| {
                let def = spell.def();
                let color = if is_chosen { TEXT } else { MUTED };
                text.spawn(label(
                    self.atlas,
                    format!("{key}  {}", def.name),
                    22.0,
                    color,
                ));
                text.spawn(label(self.atlas, def.describe(), 17.0, MUTED));
            });
        });
        if let Some(Choice { place, index, .. }) = choice {
            card.observe(move |_: On<PointerClick>, mut hands: Hands| {
                hands.order(PlayerCommand::ChooseSpell {
                    place,
                    choice: index,
                });
            });
        } else {
            card.insert(Pickable::IGNORE);
        }
    }
}

/// One of the two spells of an item.
#[derive(Clone, Copy)]
struct Choice {
    place: Place,
    item: Item,
    index: usize,
}

pub(super) fn icon_node() -> Node {
    Node {
        width: px(ICON),
        height: px(ICON),
        ..default()
    }
}

fn stats(def: &ItemDef) -> String {
    let mut parts = Vec::new();
    if def.health > 0.0 {
        parts.push(format!("+{:.0} vita", def.health));
    }
    if def.power > 0.0 {
        parts.push(format!("+{:.0}% potenza", def.power * 100.0));
    }
    if def.speed > 0.0 {
        parts.push(format!("+{:.0}% velocità", def.speed * 100.0));
    }
    if let Some(mount) = def.mount {
        parts.push(format!("+{:.0}% velocità in sella", mount.speed * 100.0));
        parts.push(format!("{:.0} vita", mount.health));
        parts.push(format!("arriva in {:.0} secondi", mount.call));
    }
    parts.join("  ")
}
