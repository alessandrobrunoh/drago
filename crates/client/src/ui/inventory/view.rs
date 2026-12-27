//! What the windows show.

use bevy::prelude::*;

use super::{
    InventoryWindow, ItemSlot, close,
    container::Container,
    hands::{
        choose_spell, click_slot, deposit_materials, drop_on_slot, drop_outside, paint_on_out,
        paint_on_over, start_drag, use_item,
    },
};
use crate::{
    actors::{ActorKind, player::PlayerCommand},
    config::{BAG_SLOTS, CHEST_SLOTS, VAULT_SLOTS},
    gold::Gold,
    items::{
        catalog::{Rune, Slot},
        chest::Chest,
        inventory::{Inventory, Item, Place},
    },
    render::atlas::{Atlas, Sheet, item_icon, rune_color, rune_icon},
    ui::{
        EDGE, GOLD, ICON, INK, MUTED, RED, SLOT, TEXT,
        durability_bar::durability_bar,
        framed, gold_text, item_card, label,
        rarity_frame::rarity_frame,
        stats::StatsWindow,
        style::{Surface, paper_text},
        text_button,
    },
};

pub const SLOT_SIZE: f32 = ICON + 6.0;

pub(super) const GAP: f32 = 5.0;

pub const BAG_COLUMNS: usize = 6;

const CHEST_COLUMNS: usize = 3;

/// What is needed to draw the windows.
pub(super) struct View<'a> {
    pub(super) atlas: &'a Atlas,
    pub(super) inventory: &'a Inventory,
    pub(super) gold: Gold,
    pub(super) chest: &'a Chest,
    /// Title of the window of the chest.
    pub(super) owner: &'static str,
    pub(super) selected: Option<Place>,
    pub(super) is_at_vault: bool,
    pub(super) is_at_sack: bool,
}

pub fn grid(columns: usize) -> Node {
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
        parent
            .spawn(framed(Node::default(), Surface::Paper))
            .with_children(|panel| {
                self.header(panel, self.owner, None, false);
                panel
                    .spawn((grid(CHEST_COLUMNS), Pickable::IGNORE))
                    .with_children(|slots| {
                        for index in 0..CHEST_SLOTS {
                            self.slot(slots, Place::Chest(index));
                        }
                    });
                panel.spawn(paper_text(
                    self.atlas,
                    "Trascina gli oggetti\nnell'inventario",
                    20.0,
                ));
            });
    }

    pub(super) fn vault(&self, parent: &mut ChildSpawnerCommands, at: ScrollPosition) {
        let vault = Container {
            title: "Deposito",
            slots: VAULT_SLOTS,
            used: self.inventory.vault_used(),
            place: Place::Vault,
            hint: "Clic destro: ritira    Rotella: scorri",
            at,
        };
        self.container(parent, vault, |buttons| {
            text_button(buttons, self.atlas, "Deposita materiali", SLOT).observe(deposit_materials);
        });
    }

    pub(super) fn inventory(&self, parent: &mut ChildSpawnerCommands, wide: bool, name: &str) {
        let columns = if wide { 8 } else { BAG_COLUMNS };
        parent
            .spawn(framed(Node::default(), Surface::Paper))
            .with_children(|panel| {
                self.header(panel, "Inventario", Some(gold_text(self.gold.0)), true);
                panel
                    .spawn((
                        Node {
                            column_gap: px(GAP),
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .with_children(|row| {
                        row.spawn((grid(if wide { 3 } else { BAG_COLUMNS }), Pickable::IGNORE))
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
                                            paper_text(self.atlas, slot.name(), 18.0),
                                            TextLayout::no_wrap(),
                                        ));
                                    });
                                }
                            });
                        if wide {
                            self.portrait(row, name);
                        }
                    });
                panel
                    .spawn((grid(columns), Pickable::IGNORE))
                    .with_children(|slots| {
                        for index in 0..BAG_SLOTS {
                            self.slot(slots, Place::Bag(index));
                        }
                    });
                let clicks = if self.is_at_vault {
                    "Trascina: sposta    Clic destro: deposita"
                } else {
                    "Clic: scheda    Trascina: sposta    Clic destro: indossa"
                };
                for line in [clicks, "Trascina fuori dalla finestra: distruggi"] {
                    panel.spawn(paper_text(self.atlas, line, 18.0));
                }
            });
    }

    fn portrait(&self, row: &mut ChildSpawnerCommands, name: &str) {
        let portrait = crate::render::sprites::portrait(ActorKind::Player);
        let size = portrait.frame.size() * portrait.zoom;
        let used = (0..BAG_SLOTS)
            .filter(|&i| self.inventory.get(Place::Bag(i), self.chest).is_some())
            .count();
        row.spawn((
            Node {
                flex_grow: 1.,
                flex_basis: px(0),
                height: px(150),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(INK),
            Pickable::IGNORE,
        ))
        .with_children(|panel| {
            panel.spawn((
                Node {
                    width: px(size.x),
                    height: px(size.y),
                    flex_shrink: 0.,
                    ..default()
                },
                self.atlas.picture(portrait.sheet, portrait.frame),
                Pickable::IGNORE,
            ));
            panel
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        max_width: px(180),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|info| {
                    let name = if name.is_empty() { "Personaggio" } else { name };
                    info.spawn(label(self.atlas, name, 26., GOLD));
                    info.spawn(label(
                        self.atlas,
                        format!("Borsa  {used} / {BAG_SLOTS}"),
                        22.,
                        TEXT,
                    ));
                });
        });
    }

    pub(super) fn header(
        &self,
        parent: &mut ChildSpawnerCommands,
        title: &str,
        note: Option<String>,
        has_stats: bool,
    ) {
        parent
            .spawn((
                Node {
                    align_items: AlignItems::Center,
                    column_gap: px(16),
                    padding: UiRect::axes(px(10), px(6)),
                    ..default()
                },
                Surface::Ribbon,
                Pickable::IGNORE,
            ))
            .with_children(|header| {
                header.spawn((
                    Node {
                        flex_grow: 1.0,
                        ..default()
                    },
                    label(self.atlas, title, 30.0, GOLD),
                ));
                if let Some(note) = note {
                    header.spawn(label(self.atlas, note, 22.0, TEXT));
                }
                if has_stats {
                    text_button(header, self.atlas, "i", SLOT).observe(
                        |_: On<PointerClick>, mut stats: ResMut<StatsWindow>| {
                            stats.is_open = !stats.is_open;
                        },
                    );
                }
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

    pub(super) fn slot(&self, parent: &mut ChildSpawnerCommands, place: Place) {
        let item = self.inventory.get(place, self.chest);
        // Gold is the border of a Masterpiece.
        let border = if self.selected == Some(place) && item.is_some() {
            Color::WHITE
        } else {
            EDGE
        };
        let mut slot = parent.spawn((
            ItemSlot(place),
            Surface::Trim,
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
            draw_item(&mut slot, self.atlas, item);
        }
        slot.observe(paint_on_over)
            .observe(paint_on_out)
            .observe(click_slot)
            .observe(start_drag)
            .observe(drop_on_slot)
            .observe(drop_outside);
    }

    pub(super) fn details(&self, parent: &mut ChildSpawnerCommands, is_at_chest: bool) {
        // At the vault, and at a sack, there is a card for what is under the
        // mouse instead.
        let has_tip = self.is_at_vault || self.is_at_sack;
        let is_shown = |place: &Place| !has_tip && !place.is_in_vault();
        let Some(place) = self.selected.filter(is_shown) else {
            return;
        };
        let Some(item) = self.inventory.get(place, self.chest) else {
            return;
        };
        if place.is_in_chest() {
            if is_at_chest {
                item_card::draw(parent, self.atlas, item, None);
            }
        } else {
            parent
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: px(6),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|column| {
                    item_card::draw(column, self.atlas, item, Some(&choose_spell(place)));
                    if matches!(place, Place::Bag(_)) && item.def().gives.is_some() {
                        text_button(column, self.atlas, "Usa", SLOT)
                            .observe(use_item(place, item.id));
                    }
                });
        }
    }
}

/// What is in a square: the item, its tier and how many pieces they are.
pub fn draw_item(slot: &mut EntityCommands, atlas: &Atlas, item: Item) {
    slot.with_child((
        icon_node(),
        atlas.picture(Sheet::Effects, item_icon(item.id)),
        Pickable::IGNORE,
    ));
    if item.has_rarity() {
        rarity_frame(slot, item.rarity);
    }
    if item.has_wear() {
        slot.with_child(durability_bar(item.durability));
    }
    if let Some(rune) = item.rune.or_else(|| Rune::from_item(item.id)) {
        let mut picture = atlas.picture(Sheet::Runes, rune_icon(rune));
        let mut border = rune_color(rune);
        // A broken rune stays on the weapon, dead and crossed out.
        if item.rune_broken {
            picture.color = Color::srgb(0.35, 0.35, 0.35);
            border = MUTED;
        }
        slot.with_children(|square| {
            let mut badge = square.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    top: px(1),
                    right: px(1),
                    width: px(22),
                    height: px(22),
                    border: px(2).all(),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(SLOT),
                BorderColor::all(border),
                picture,
                Pickable::IGNORE,
            ));
            if item.rune_broken {
                badge.with_child(label(atlas, "X", 18.0, RED));
            }
        });
    }
    if let Some(tier) = item.def().tier {
        let color = item_card::tier_color(tier);
        slot.with_child(mark(atlas, tier, color, px(0), Val::Auto));
    }
    if item.count > 1 {
        slot.with_child(mark(atlas, item.count, GOLD, Val::Auto, px(0)));
    }
}

/// A number over the right side of an icon, at the bottom or at the top.
fn mark(atlas: &Atlas, number: u8, color: Color, bottom: Val, top: Val) -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            right: px(0),
            bottom,
            top,
            padding: UiRect::horizontal(px(4)),
            ..default()
        },
        BackgroundColor(INK),
        Pickable::IGNORE,
        children![label(atlas, number.to_string(), 18.0, color)],
    )
}

pub(super) fn icon_node() -> Node {
    Node {
        width: px(ICON),
        height: px(ICON),
        ..default()
    }
}
