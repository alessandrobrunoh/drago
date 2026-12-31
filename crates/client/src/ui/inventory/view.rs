//! What the windows show.

use bevy::prelude::*;

use super::{
    InventoryWindow, ItemSlot, close,
    container::SlotList,
    hands::{
        Rest, choose_spell, click_slot, drop_on_slot, drop_outside, paint_on_out, paint_on_over,
        start_drag, tidy, use_item,
    },
    vault::Filter,
};
use crate::{
    actors::player::PlayerCommand,
    config::{BAG_SLOTS, CHEST_SLOTS},
    gold::Gold,
    guilds::GuildTag,
    items::{
        catalog::{ItemId, Slot},
        chest::Chest,
        inventory::{Beside, Inventory, Item, Place},
        tabs::{OpenTab, TabList, WhichTab},
    },
    render::{
        atlas::{Atlas, Sheet, item_icon},
        portraits,
    },
    settings::Theme,
    ui::{
        EDGE, GOLD, INK, SLOT, TEXT,
        durability_bar::durability_bar,
        framed, gold_text, hero_of, item_card, label,
        rarity_frame::rarity_frame,
        runic::rune_badge,
        stats::StatsWindow,
        style::{INNER, ROUND, Surface, paper_text},
        text_button,
        weight::{self, Load},
    },
};

/// Side of a square. What is inside, the border of 3 excluded, is 42.
pub const SLOT_SIZE: f32 = 48.0;
/// Side of the icon in a square.
pub(super) const SLOT_ICON: f32 = 38.0;
/// Our whole body, beside what is worn.
const PORTRAIT: Vec2 = Vec2::new(62.0, 93.0);

pub(super) const GAP: f32 = 5.0;

pub const BAG_COLUMNS: usize = 8;

/// What is worn takes two rows of these, with its name under each square.
const WORN_COLUMNS: usize = 4;
const WORN_WIDTH: f32 = 58.0;

#[derive(Component)]
pub(in crate::ui) struct InventoryPanel;

#[derive(Component)]
pub(in crate::ui) struct StatsTab;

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
    /// The tabs of the vault, the content of the one that is not Principale and
    /// which one is on the screen.
    pub(super) tabs: Option<&'a TabList>,
    pub(super) open: Option<&'a OpenTab>,
    pub(super) shown: WhichTab,
    pub(super) guild: Option<&'a GuildTag>,
    /// The kind of items looked for in the vault.
    pub(super) filter: Filter,
    /// Whether the full card of an item does not fit between the two sidebars.
    pub(super) is_narrow: bool,
    /// What the player carries. Nothing where weight does not count.
    pub(super) load: Option<Load>,
    pub(super) theme: Theme,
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
                // The inventory beside it closes both. In a window of 1280 pixels
                // there is just enough room for the two and a card.
                panel.spawn((
                    Node {
                        padding: UiRect::axes(px(10), px(6)),
                        ..default()
                    },
                    Surface::Ribbon,
                    Pickable::IGNORE,
                    children![label(self.atlas, self.owner, 24.0, GOLD)],
                ));
                panel
                    .spawn((grid(CHEST_COLUMNS), Pickable::IGNORE))
                    .with_children(|slots| {
                        for index in 0..CHEST_SLOTS {
                            self.slot(slots, Place::Chest(index));
                        }
                    });
                panel.spawn(paper_text(self.atlas, "Maiusc + clic:\nprendi", 20.0));
            });
    }

    pub(super) fn inventory(
        &self,
        parent: &mut ChildSpawnerCommands,
        at: ScrollPosition,
        name: &str,
    ) {
        parent
            .spawn((
                InventoryPanel,
                framed(
                    Node {
                        width: px(crate::ui::SIDEBAR_WIDTH),
                        align_self: AlignSelf::Stretch,
                        flex_shrink: 0.0,
                        ..default()
                    },
                    Surface::Paper,
                ),
            ))
            .with_children(|panel| {
                self.header(panel, "Inventario", Some(gold_text(self.gold.0)), false);
                let mut toggle = text_button(panel, self.atlas, "<", SLOT);
                toggle.insert((
                    StatsTab,
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(-38),
                        top: px(80),
                        width: px(38),
                        height: px(74),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    GlobalZIndex(3),
                ));
                toggle.observe(|click: On<PointerClick>, mut stats: ResMut<StatsWindow>| {
                    if click.button == PointerButton::Primary {
                        stats.is_open = !stats.is_open;
                    }
                });
                self.worn_and_portrait(panel, name);
                panel
                    .spawn((
                        SlotList::Bag,
                        Node {
                            grid_auto_rows: vec![GridTrack::px(SLOT_SIZE)],
                            align_content: AlignContent::FlexStart,
                            flex_grow: 1.0,
                            min_height: px(0),
                            overflow: Overflow::scroll_y(),
                            ..grid(BAG_COLUMNS)
                        },
                        at,
                    ))
                    .observe(crate::ui::scroll)
                    .with_children(|slots| {
                        for index in 0..BAG_SLOTS {
                            self.slot(slots, Place::Bag(index));
                        }
                    });
                self.under_bag(panel);
                for line in [
                    "Clic destro: indossa    Maiusc + clic: sposta",
                    "Ctrl + clic: dividi    Trascina fuori: distruggi",
                ] {
                    panel.spawn(paper_text(self.atlas, line, 18.0));
                }
            });
    }

    fn worn_and_portrait(&self, panel: &mut ChildSpawnerCommands, name: &str) {
        panel
            .spawn((
                Node {
                    column_gap: px(GAP),
                    align_items: AlignItems::Center,
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|row| {
                let squares = Node {
                    grid_template_columns: RepeatedGridTrack::px(WORN_COLUMNS, WORN_WIDTH),
                    ..grid(WORN_COLUMNS)
                };
                row.spawn((squares, Pickable::IGNORE))
                    .with_children(|worn| {
                        for slot in Slot::ALL {
                            worn.spawn((
                                Node {
                                    // A long name does not move the squares.
                                    width: px(WORN_WIDTH),
                                    flex_direction: FlexDirection::Column,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                Pickable::IGNORE,
                            ))
                            .with_children(|column| {
                                self.slot(column, Place::Equipped(slot));
                                column.spawn((
                                    paper_text(self.atlas, short_name(slot), 18.0),
                                    TextLayout::no_wrap(),
                                ));
                            });
                        }
                    });
                self.portrait(row, name);
            });
    }

    /// The weight of what is carried, and the button that tidies the bag.
    fn under_bag(&self, panel: &mut ChildSpawnerCommands) {
        panel
            .spawn((
                Node {
                    align_items: AlignItems::Center,
                    column_gap: px(10),
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|row| {
                let holder = Node {
                    flex_grow: 1.0,
                    min_width: px(0),
                    ..default()
                };
                row.spawn((holder, Pickable::IGNORE))
                    .with_children(|holder| {
                        if let Some(load) = self.load {
                            self.carried(holder, load);
                        }
                    });
                text_button(row, self.atlas, "Ordina", SLOT).observe(tidy);
            });
    }

    /// "142 / 100 kg", and the speed that it costs.
    fn carried(&self, parent: &mut ChildSpawnerCommands, load: Load) {
        parent
            .spawn((
                Node {
                    align_items: AlignItems::Center,
                    column_gap: px(10),
                    flex_grow: 1.0,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|row| {
                let text = load.text();
                if !load.is_over() {
                    row.spawn((paper_text(self.atlas, text, 18.0), TextLayout::no_wrap()));
                    weight::meter(row, load.weight / load.limit, false);
                    return;
                }
                row.spawn((
                    weight::red_text(self.atlas, text, 18.0, self.theme),
                    TextLayout::no_wrap(),
                ));
                weight::meter(row, 1.0, true);
                let lost = format!("-{}% velocità", load.lost());
                row.spawn((
                    weight::red_text(self.atlas, lost, 18.0, self.theme),
                    TextLayout::no_wrap(),
                ));
            });
    }

    fn portrait(&self, row: &mut ChildSpawnerCommands, name: &str) {
        let body = portraits::body(hero_of(self.inventory.equipped(Slot::Weapon)));
        let used = (0..BAG_SLOTS)
            .filter(|&i| self.inventory.get(Place::Bag(i), self.chest).is_some())
            .count();
        row.spawn((
            Node {
                flex_grow: 1.,
                flex_basis: px(0),
                min_width: px(0),
                height: px(150),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                overflow: Overflow::clip(),
                border_radius: ROUND,
                ..default()
            },
            BackgroundColor(INK),
            Pickable::IGNORE,
        ))
        .with_children(|panel| {
            panel.spawn((
                Node {
                    width: px(PORTRAIT.x),
                    height: px(PORTRAIT.y),
                    flex_shrink: 0.,
                    ..default()
                },
                self.atlas.picture(Sheet::Portraits, body),
                Pickable::IGNORE,
            ));
            let name = if name.is_empty() { "Personaggio" } else { name };
            panel.spawn((label(self.atlas, name, 22., GOLD), TextLayout::no_wrap()));
            panel.spawn((
                label(
                    self.atlas,
                    format!("Borsa  {used} / {BAG_SLOTS}"),
                    20.,
                    TEXT,
                ),
                TextLayout::no_wrap(),
            ));
        });
    }

    pub(super) fn header(
        &self,
        parent: &mut ChildSpawnerCommands,
        title: &str,
        note: Option<String>,
        _has_stats: bool,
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

    /// What is in a place, chest and open tab included.
    fn item(&self, place: Place) -> Option<Item> {
        let beside = match self.open {
            Some(open) if place.is_in_tab() => Beside::from(open),
            _ => Beside::Chest(self.chest),
        };
        self.inventory.get_beside(place, beside)
    }

    pub(super) fn slot(&self, parent: &mut ChildSpawnerCommands, place: Place) {
        self.tab_slot(parent, place, (true, true));
    }

    /// A square of a tab where not everything is allowed looks different.
    pub(super) fn tab_slot(
        &self,
        parent: &mut ChildSpawnerCommands,
        place: Place,
        (can_put, can_take): (bool, bool),
    ) {
        let item = self.item(place);
        let is_limited = !can_put || !can_take;
        // Red where nothing comes out, faded where nothing goes in.
        let (fill, edge) = match (can_put, can_take) {
            (true, true) => (SLOT, EDGE),
            (_, false) => (Color::srgb_u8(84, 34, 66), Color::srgb_u8(176, 58, 92)),
            (false, true) => (Color::srgb_u8(44, 41, 60), Color::srgb_u8(84, 79, 104)),
        };
        // Gold is the border of a Masterpiece.
        let border = if self.selected == Some(place) && item.is_some() {
            Color::WHITE
        } else {
            edge
        };
        let mut slot = parent.spawn((
            ItemSlot(place),
            Surface::Trim,
            Node {
                width: px(SLOT_SIZE),
                height: px(SLOT_SIZE),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: px(3).all(),
                ..default()
            },
            BackgroundColor(fill),
            BorderColor::all(border),
        ));
        if is_limited {
            slot.insert(Rest(fill));
        }
        if place.needs_vault() {
            let shown = Visibility::Hidden;
            slot.with_child((Veil(item.map(|item| item.id)), veil(), shown));
        }
        if let Some(item) = item {
            draw_item(&mut slot, self.atlas, item);
            // A veil over what stays there.
            if !can_take {
                slot.with_child((
                    Node {
                        position_type: PositionType::Absolute,
                        width: percent(100),
                        height: percent(100),
                        border_radius: INNER,
                        ..default()
                    },
                    BackgroundColor(INK.with_alpha(0.45)),
                    Pickable::IGNORE,
                ));
            }
        }
        slot.observe(paint_on_over)
            .observe(paint_on_out)
            .observe(click_slot)
            .observe(start_drag)
            .observe(drop_on_slot)
            .observe(drop_outside);
    }

    pub(super) fn details(
        &self,
        parent: &mut ChildSpawnerCommands,
        is_at_chest: bool,
        loot: bool,
        offset: Vec2,
    ) {
        // Between two sidebars only the small card fits: it takes the middle, and
        // at most touches their frames.
        let narrow = self.is_narrow;
        let middle = narrow && !loot;
        let Some(place) = self.selected else {
            return;
        };
        let item = match place {
            Place::Tab(index) => self
                .open
                .filter(|tab| tab.id == self.shown)
                .and_then(|tab| tab.items.get(index))
                .copied()
                .flatten(),
            _ if place.needs_vault() && !self.is_at_vault => None,
            _ => self.inventory.get(place, self.chest),
        };
        let Some(item) = item else {
            return;
        };
        if place.is_in_chest() && !is_at_chest {
            return;
        }
        parent
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    right: if middle {
                        px(0)
                    } else if loot {
                        auto()
                    } else {
                        px(crate::ui::SIDEBAR_WIDTH + 22.0)
                    },
                    left: if middle {
                        px(0)
                    } else if loot {
                        px(14)
                    } else {
                        auto()
                    },
                    align_items: if middle {
                        AlignItems::Center
                    } else {
                        default()
                    },
                    top: px(14),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(6),
                    ..default()
                },
                GlobalZIndex(3),
                detail_translation(offset),
                Pickable::IGNORE,
            ))
            .with_children(|column| {
                let card = column.target_entity();
                column
                    .spawn((
                        Node {
                            padding: px(6).all(),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::SpaceBetween,
                            min_width: px(if narrow { 352 } else { 410 }),
                            border_radius: ROUND,
                            ..default()
                        },
                        BackgroundColor(INK),
                    ))
                    .with_children(|bar| {
                        bar.spawn(label(self.atlas, "Dettaglio oggetto", 21.0, TEXT));
                        text_button(bar, self.atlas, "Chiudi", SLOT).observe(
                            |click: On<PointerClick>, mut window: ResMut<InventoryWindow>| {
                                if click.button == PointerButton::Primary {
                                    window.selected = None;
                                }
                            },
                        );
                    })
                    .observe(
                        move |event: On<PointerDrag>,
                              mut window: ResMut<InventoryWindow>,
                              mut nodes: Query<&mut UiTransform>,
                              scale: Res<UiScale>| {
                            if event.button != PointerButton::Primary {
                                return;
                            }
                            if let Ok(mut transform) = nodes.get_mut(card) {
                                let offset = &mut window.bypass_change_detection().detail_offset;
                                *offset += event.delta / scale.0;
                                *transform = detail_translation(*offset);
                            }
                        },
                    );
                let choose = choose_spell(place);
                let is_own = !place.is_in_chest() && !place.needs_vault();
                let choose: Option<item_card::OnSpell> = is_own.then_some(&choose);
                if narrow {
                    item_card::draw(column, self.atlas, item, choose);
                } else {
                    let slot = item.def().slot;
                    let worn = slot.and_then(|slot| self.inventory.equipped(slot));
                    item_card::draw_detail(column, self.atlas, item, worn, choose);
                }
                if matches!(place, Place::Bag(_)) && item.def().gives.is_some() {
                    text_button(column, self.atlas, "Usa", SLOT).observe(use_item(place, item.id));
                }
            });
    }
}

fn detail_translation(offset: Vec2) -> UiTransform {
    UiTransform::from_translation(Val2::px(offset.x, offset.y))
}

/// The word under a square, which is narrow.
fn short_name(slot: Slot) -> &'static str {
    match slot {
        Slot::Mount => "Animale",
        _ => slot.name(),
    }
}

/// What is in a square: the item, its tier and how many pieces they are.
pub fn draw_item(slot: &mut EntityCommands, atlas: &Atlas, item: Item) {
    slot.with_child((
        icon_node(),
        atlas.picture(Sheet::Icons, item_icon(item.id)),
        Pickable::IGNORE,
    ));
    if item.has_rarity() {
        rarity_frame(slot, item.rarity);
    }
    if item.has_wear() {
        slot.with_child(durability_bar(item.durability));
    }
    if let Some(rune) = item.rune {
        slot.with_child(rune_badge(atlas, rune, item.rune_broken, 18.0));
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
            border_radius: INNER,
            ..default()
        },
        BackgroundColor(INK),
        Pickable::IGNORE,
        children![label(atlas, number.to_string(), 18.0, color)],
    )
}

/// Darkens a square of the vault that the search does not ask for. It knows
/// what is in it.
#[derive(Component)]
pub(super) struct Veil(pub(super) Option<ItemId>);

fn veil() -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            border_radius: INNER,
            ..default()
        },
        BackgroundColor(INK.with_alpha(0.7)),
        Pickable::IGNORE,
    )
}

pub(super) fn icon_node() -> Node {
    Node {
        width: px(SLOT_ICON),
        height: px(SLOT_ICON),
        ..default()
    }
}
