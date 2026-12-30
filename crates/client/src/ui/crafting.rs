//! The window of the crafters: what they can make on the left, the chosen item
//! with its recipe on the right. Who sells at a fixed price has it too, with the
//! price in place of the recipe.
//!
//! It is open while the player has [`AtCrafter`], and like the inventory it is
//! built again whenever something changes. The two take the same space, so only
//! one is open: see `inventory::use_keys`, which has the keys of both.

use bevy::prelude::*;

use super::{
    EDGE, GOLD, GREEN, MUTED, RED, SLOT, TEXT, button, button_frame, gold_text,
    inventory::{self, InventoryWindow},
    item_card, label, panel, scroll,
    style::{Surface, heading},
    text_button, window_place,
};
use crate::{
    actors::player::PlayerCommand,
    gold::Gold,
    input::{FULL_BAG, Notice},
    items::{
        catalog::{ItemId, NpcId, Rune, Slot},
        crafting::{AtCrafter, Refusal, craft},
        inventory::{Inventory, Item},
    },
    online::LocalPlayer,
    render::{
        DrawSet,
        atlas::{Atlas, Sheet, item_icon},
    },
    state::AppState,
};

/// In a taller screen the window does not grow any more.
const HEIGHT: f32 = 760.0;
const LIST_WIDTH: f32 = 230.0;
/// Side of the small icons: their 18 pixels at twice their size.
const SMALL_ICON: f32 = 36.0;

/// What the player is reading. It is the same the next time the window opens.
#[derive(Resource, Debug)]
pub struct CraftingWindow {
    /// The item, of the chosen tier.
    pub chosen: ItemId,
}

impl Default for CraftingWindow {
    fn default() -> Self {
        Self {
            chosen: ItemId::RunicSabre,
        }
    }
}

impl CraftingWindow {
    /// Another item, of the same tier when it exists.
    fn choose(&mut self, item: ItemId) {
        let tier = self.chosen.def().tier;
        self.chosen = item
            .tiers()
            .find(|other| other.def().tier == tier)
            .unwrap_or(item);
    }

    /// The item to show in front of this crafter: the first of theirs, when they
    /// do not have the one that the player was reading somewhere else.
    fn shown(&self, crafter: NpcId) -> ItemId {
        if self.chosen.is_made_by(crafter) {
            return self.chosen;
        }
        ItemId::made_by(crafter).next().unwrap_or(self.chosen)
    }
}

#[derive(Component)]
struct Workshop;
#[derive(Component)]
struct ItemList;
#[derive(Component)]
struct CardView;

pub struct CraftingPlugin;

impl Plugin for CraftingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CraftingWindow>().add_systems(
            Update,
            rebuild
                .after(DrawSet::Input)
                .after(inventory::use_keys)
                .run_if(in_state(AppState::Playing)),
        );
    }
}

fn rebuild(
    mut commands: Commands,
    atlas: Res<Atlas>,
    window: Res<CraftingWindow>,
    bag: Res<InventoryWindow>,
    player: Single<(Ref<Inventory>, Ref<Gold>, Option<&AtCrafter>), With<LocalPlayer>>,
    mut last: Local<Option<(NpcId, ItemId)>>,
    lists: Query<&ScrollPosition, With<ItemList>>,
    cards: Query<&ScrollPosition, With<CardView>>,
    drawn: Query<Entity, With<Workshop>>,
) {
    let (inventory, gold, crafter) = player.into_inner();
    let wanted = crafter
        // The merchants and the guide of the dungeons have a window of their own.
        .filter(|crafter| !bag.is_open && crafter.0.def().is_crafter())
        .map(|crafter| (crafter.0, window.shown(crafter.0)));
    let is_stale = inventory.is_changed() || gold.is_changed();
    if *last == wanted && (wanted.is_none() || !is_stale) {
        return;
    }
    let first_tier = |seen: Option<(NpcId, ItemId)>| seen.map(|(_, item)| item.first_tier());
    let is_same_item = first_tier(*last) == first_tier(wanted);
    *last = wanted;
    // The new lists start from where the player had moved the old ones.
    let list_at = lists.iter().next().cloned().unwrap_or_default();
    let card_at = cards
        .iter()
        .next()
        .filter(|_| is_same_item)
        .cloned()
        .unwrap_or_default();
    for entity in &drawn {
        commands.entity(entity).despawn();
    }
    let Some((crafter, chosen)) = wanted else {
        return;
    };
    let view = View {
        atlas: &atlas,
        inventory: &inventory,
        gold: *gold,
        crafter,
        chosen,
    };
    commands
        .spawn((
            Workshop,
            window_place(),
            Pickable::IGNORE,
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|place| {
            place
                .spawn(panel(Node {
                    height: percent(100),
                    max_height: px(HEIGHT),
                    ..default()
                }))
                .with_children(|panel| {
                    view.header(panel);
                    panel
                        .spawn((
                            Node {
                                flex_grow: 1.0,
                                min_height: px(0),
                                column_gap: px(10),
                                ..default()
                            },
                            Pickable::IGNORE,
                        ))
                        .with_children(|body| {
                            view.list(body, list_at);
                            view.item(body, card_at);
                        });
                    view.recipe(panel);
                });
        });
}

/// What is needed to draw the window.
struct View<'a> {
    atlas: &'a Atlas,
    inventory: &'a Inventory,
    gold: Gold,
    crafter: NpcId,
    chosen: ItemId,
}

impl View<'_> {
    fn header(&self, parent: &mut ChildSpawnerCommands) {
        let def = self.crafter.def();
        parent
            .spawn((
                Node {
                    align_items: AlignItems::Center,
                    column_gap: px(14),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|header| {
                header.spawn(heading(self.atlas, def.name));
                header.spawn((
                    Node {
                        flex_grow: 1.0,
                        ..default()
                    },
                    label(self.atlas, def.trade, 21.0, TEXT),
                ));
                header.spawn(label(self.atlas, "Rotella: scorri", 18.0, MUTED));
                text_button(header, self.atlas, "X", SLOT).observe(
                    |_: On<PointerClick>, mut orders: MessageWriter<PlayerCommand>| {
                        orders.write(PlayerCommand::CloseCrafter);
                    },
                );
            });
    }

    /// What can be crafted, grouped by slot; Oreste also has trial runes.
    fn list(&self, parent: &mut ChildSpawnerCommands, at: ScrollPosition) {
        parent
            .spawn((
                ItemList,
                Node {
                    width: px(LIST_WIDTH),
                    flex_shrink: 0.0,
                    flex_direction: FlexDirection::Column,
                    row_gap: px(3),
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
                at,
            ))
            .observe(scroll)
            .with_children(|list| {
                // The runic weapons and the runes come first, on their own.
                let mut ordinary = Vec::new();
                let mut weapons = Vec::new();
                let mut runes = Vec::new();
                for item in ItemId::made_by(self.crafter) {
                    if item.is_runic() {
                        weapons.push(item);
                    } else if Rune::from_item(item).is_some() {
                        runes.push(item);
                    } else {
                        ordinary.push(item);
                    }
                }
                for (title, items) in [("Armi runiche", weapons), ("Rune", runes)] {
                    if !items.is_empty() {
                        list.spawn((
                            Node {
                                flex_shrink: 0.0,
                                ..default()
                            },
                            label(self.atlas, title, 21.0, GOLD),
                        ));
                        for item in items {
                            self.entry(list, item);
                        }
                    }
                }
                for slot in Slot::ALL.into_iter().map(Some).chain([None]) {
                    let mut items = ordinary
                        .iter()
                        .copied()
                        .filter(|item| item.def().slot == slot)
                        .peekable();
                    if items.peek().is_none() {
                        continue;
                    }
                    list.spawn((
                        Node {
                            flex_shrink: 0.0,
                            ..default()
                        },
                        label(self.atlas, slot.map_or("Altro", group_name), 21.0, GOLD),
                    ));
                    for item in items {
                        self.entry(list, item);
                    }
                }
            });
    }

    fn entry(&self, list: &mut ChildSpawnerCommands, item: ItemId) {
        let is_chosen = self.chosen.first_tier() == item;
        let (edge, ink) = if is_chosen {
            (Color::WHITE, GOLD)
        } else {
            (EDGE, TEXT)
        };
        let mut entry = list.spawn((
            Node {
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                column_gap: px(8),
                padding: px(2).all(),
                border: px(2).all(),
                ..default()
            },
            BorderColor::all(edge),
            Surface::Trim,
        ));
        button(&mut entry, SLOT);
        entry
            .with_children(|entry| {
                self.small_icon(entry, item);
                entry.spawn(label(self.atlas, item.def().name, 20.0, ink));
            })
            .observe(
                move |_: On<PointerClick>, mut window: ResMut<CraftingWindow>| window.choose(item),
            );
    }

    fn small_icon(&self, parent: &mut ChildSpawnerCommands, item: ItemId) {
        parent.spawn((
            Node {
                width: px(SMALL_ICON),
                height: px(SMALL_ICON),
                flex_shrink: 0.0,
                ..default()
            },
            self.atlas.picture(Sheet::Effects, item_icon(item)),
            Pickable::IGNORE,
        ));
    }

    /// The tiers to choose from, and the same card of the inventory.
    fn item(&self, parent: &mut ChildSpawnerCommands, at: ScrollPosition) {
        parent
            .spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(6),
                    min_height: px(0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|column| {
                self.tiers(column);
                column
                    .spawn((
                        CardView,
                        Node {
                            flex_direction: FlexDirection::Column,
                            min_height: px(0),
                            overflow: Overflow::scroll_y(),
                            ..default()
                        },
                        at,
                    ))
                    .observe(scroll)
                    .with_children(|view| {
                        // It scrolls instead of becoming shorter.
                        view.spawn(Node {
                            flex_shrink: 0.0,
                            ..default()
                        })
                        .with_children(|place| {
                            item_card::draw(place, self.atlas, Item::new(self.chosen), None);
                        });
                    });
            });
    }

    fn tiers(&self, parent: &mut ChildSpawnerCommands) {
        parent
            .spawn((
                Node {
                    align_items: AlignItems::Center,
                    column_gap: px(8),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|row| {
                for item in self.chosen.tiers() {
                    let Some(tier) = item.def().tier else {
                        continue;
                    };
                    let mut tier_button = text_button(row, self.atlas, &format!("T{tier}"), SLOT);
                    if item == self.chosen {
                        tier_button.insert((Surface::Ribbon, BorderColor::all(GOLD)));
                    }
                    tier_button.observe(
                        move |_: On<PointerClick>, mut window: ResMut<CraftingWindow>| {
                            window.chosen = item;
                        },
                    );
                }
                // The bag cannot be seen from here: this says that it worked.
                let owned = format!("Nella borsa: {}", self.inventory.count(self.chosen));
                row.spawn(label(self.atlas, owned, 20.0, MUTED));
            });
    }

    fn recipe(&self, parent: &mut ChildSpawnerCommands) {
        let is_free = self.crafter.def().is_free;
        let price = self.crafter.def().price(self.chosen);
        let answer = craft(self.inventory, self.gold, self.chosen, self.crafter, None).err();
        let news = match answer {
            Some(Refusal::FullBag) if price.is_some() => "Prezzo    La borsa è piena",
            Some(Refusal::FullBag) => "Ricetta    La borsa è piena",
            Some(Refusal::MissingMaterials) => "Ricetta    Ti mancano dei materiali",
            Some(Refusal::NoGold) => "Prezzo    Non hai abbastanza Gold",
            Some(Refusal::NoRecipe) => "Non si può creare",
            None if price.is_some() => "Prezzo",
            None if is_free => "Ricetta    Gratis: i materiali non servono",
            None => "Ricetta",
        };
        parent
            .spawn((
                Node {
                    align_items: AlignItems::Center,
                    column_gap: px(12),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|row| {
                row.spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: px(4),
                        flex_grow: 1.0,
                        flex_basis: px(0),
                        min_width: px(0),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|column| {
                    let ink = if answer.is_some() {
                        RED.lighter(0.28)
                    } else {
                        GOLD
                    };
                    column.spawn(label(self.atlas, news, 21.0, ink));
                    match price {
                        Some(price) => self.price(column, price.into()),
                        None => self.materials(column, is_free),
                    }
                });
                // With a full bag it still answers, to say why it does nothing.
                let is_on = matches!(answer, None | Some(Refusal::FullBag));
                let (color, ink) = if is_on { (RED, TEXT) } else { (SLOT, MUTED) };
                let mut create = row.spawn(button_frame(color));
                let verb = if price.is_some() { "Compra" } else { "Crea" };
                create.with_child(label(self.atlas, verb, 26.0, ink));
                if is_on {
                    button(&mut create, color);
                    create.observe(ask_to_craft);
                }
            });
    }

    fn price(&self, parent: &mut ChildSpawnerCommands, price: u64) {
        let color = if self.gold.0 >= price {
            GREEN.lighter(0.15)
        } else {
            RED.lighter(0.28)
        };
        parent.spawn(label(self.atlas, gold_text(price), 26.0, color));
        let owned = format!("ne hai {}", gold_text(self.gold.0));
        parent.spawn(label(self.atlas, owned, 18.0, MUTED));
    }

    fn materials(&self, parent: &mut ChildSpawnerCommands, is_free: bool) {
        parent
            .spawn((
                Node {
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: px(14),
                    row_gap: px(4),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|row| {
                for (material, count) in self.chosen.recipe() {
                    let owned = self.inventory.count(material);
                    let color = if is_free {
                        MUTED
                    } else if owned >= count {
                        GREEN.lighter(0.15)
                    } else {
                        RED.lighter(0.28)
                    };
                    row.spawn((
                        Node {
                            align_items: AlignItems::Center,
                            column_gap: px(6),
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .with_children(|entry| {
                        self.small_icon(entry, material);
                        entry
                            .spawn((
                                Node {
                                    flex_direction: FlexDirection::Column,
                                    ..default()
                                },
                                Pickable::IGNORE,
                            ))
                            .with_children(|texts| {
                                texts.spawn(label(self.atlas, material.def().name, 18.0, TEXT));
                                let amount = format!("ne hai {owned} di {count}");
                                texts.spawn(label(self.atlas, amount, 18.0, color));
                            });
                    });
                }
            });
    }
}

fn group_name(slot: Slot) -> &'static str {
    match slot {
        Slot::Weapon => "Armi",
        Slot::Helmet => "Elmi",
        Slot::Armor => "Armature",
        Slot::Shoes => "Scarpe",
        Slot::Mount => "Cavalcature",
        Slot::Tool => "Attrezzi",
        Slot::Potion => "Pozioni",
        Slot::Food => "Cibi",
    }
}

/// The rules have the last word, but what they will say is already known here.
fn ask_to_craft(
    click: On<PointerClick>,
    window: Res<CraftingWindow>,
    player: Single<(&Inventory, &Gold, &AtCrafter), With<LocalPlayer>>,
    mut orders: MessageWriter<PlayerCommand>,
    mut notices: MessageWriter<Notice>,
) {
    if click.button != PointerButton::Primary {
        return;
    }
    let (inventory, gold, crafter) = *player;
    let item = window.shown(crafter.0);
    match craft(inventory, *gold, item, crafter.0, None) {
        Ok(_) => {
            orders.write(PlayerCommand::Craft(item));
        }
        Err(Refusal::FullBag) => {
            notices.write(FULL_BAG);
        }
        Err(Refusal::MissingMaterials | Refusal::NoGold | Refusal::NoRecipe) => {}
    }
}
