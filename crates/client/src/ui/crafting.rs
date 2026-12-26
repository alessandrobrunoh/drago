//! The window of the crafters: what they can make on the left, the chosen item
//! with its recipe on the right.
//!
//! It is open while the player has [`AtCrafter`], and like the inventory it is
//! built again whenever something changes. The two take the same space, so only
//! one is open: see `inventory::use_keys`, which has the keys of both.

use bevy::prelude::*;

use super::{
    EDGE, GOLD, GREEN, MUTED, RED, SLOT, TEXT, button, button_frame,
    inventory::{self, InventoryWindow},
    item_card, label, panel, scroll, text_button, window_place,
};
use crate::{
    actors::player::PlayerCommand,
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
const HEIGHT: f32 = 640.0;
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
            chosen: ItemId::Sword,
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
    player: Single<(Ref<Inventory>, Option<&AtCrafter>), With<LocalPlayer>>,
    mut last: Local<Option<(NpcId, ItemId)>>,
    lists: Query<&ScrollPosition, With<ItemList>>,
    cards: Query<&ScrollPosition, With<CardView>>,
    drawn: Query<Entity, With<Workshop>>,
) {
    let (inventory, crafter) = player.into_inner();
    let wanted = crafter
        // The guide of the dungeons has a window of their own.
        .filter(|crafter| !bag.is_open && !crafter.0.def().opens_dungeons)
        .map(|crafter| (crafter.0, window.chosen));
    if *last == wanted && (wanted.is_none() || !inventory.is_changed()) {
        return;
    }
    let is_same_item =
        last.is_some_and(|(_, item)| item.first_tier() == window.chosen.first_tier());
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
                header.spawn(label(self.atlas, def.name, 30.0, GOLD));
                header.spawn((
                    Node {
                        flex_grow: 1.0,
                        ..default()
                    },
                    label(self.atlas, def.trade, 22.0, TEXT),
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
                for slot in Slot::ALL {
                    let mut items = ItemId::made_by(self.crafter)
                        .filter(|item| item.def().slot == Some(slot))
                        .peekable();
                    if items.peek().is_none() {
                        continue;
                    }
                    list.spawn((
                        Node {
                            flex_shrink: 0.0,
                            ..default()
                        },
                        label(self.atlas, group_name(slot), 20.0, MUTED),
                    ));
                    for item in items {
                        self.entry(list, item);
                    }
                }
                // Runic weapons and runes have no recipe: only a debug build
                // gives them away, to try them.
                if cfg!(debug_assertions) && self.crafter == NpcId::FreeCrafter {
                    let weapons = ItemId::ALL
                        .into_iter()
                        .filter(|item| item.is_runic() && item.def().like.is_none());
                    let runes = Rune::ALL.into_iter().map(Rune::item);
                    for (title, items) in [
                        ("Armi runiche per la prova", weapons.collect::<Vec<_>>()),
                        ("Rune per la prova", runes.collect()),
                    ] {
                        list.spawn((
                            Node {
                                flex_shrink: 0.0,
                                ..default()
                            },
                            label(self.atlas, title, 20.0, MUTED),
                        ));
                        for item in items {
                            self.entry(list, item);
                        }
                    }
                }
            });
    }

    fn entry(&self, list: &mut ChildSpawnerCommands, item: ItemId) {
        let is_chosen = self.chosen.first_tier() == item;
        let (edge, ink) = if is_chosen {
            (GOLD, GOLD)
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
                    let color = if item == self.chosen { RED } else { SLOT };
                    text_button(row, self.atlas, &format!("T{tier}"), color).observe(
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
        let answer = craft(self.inventory, self.chosen, self.crafter, None).err();
        let news = match answer {
            Some(Refusal::FullBag) => "Ricetta    La borsa è piena",
            Some(Refusal::MissingMaterials) => "Ricetta    Ti mancano dei materiali",
            Some(Refusal::NoRecipe) => "Non si può creare",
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
                    column.spawn(label(self.atlas, news, 20.0, GOLD));
                    self.materials(column, is_free);
                });
                // With a full bag it still answers, to say why it does nothing.
                let is_on = matches!(answer, None | Some(Refusal::FullBag));
                let (color, ink) = if is_on { (RED, TEXT) } else { (SLOT, MUTED) };
                let mut create = row.spawn(button_frame(color));
                create.with_child(label(self.atlas, "Crea", 28.0, ink));
                if is_on {
                    button(&mut create, color);
                    create.observe(ask_to_craft);
                }
            });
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
                        RED.lighter(0.15)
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
    }
}

/// The rules have the last word, but what they will say is already known here.
fn ask_to_craft(
    click: On<PointerClick>,
    window: Res<CraftingWindow>,
    player: Single<(&Inventory, &AtCrafter), With<LocalPlayer>>,
    mut orders: MessageWriter<PlayerCommand>,
    mut notices: MessageWriter<Notice>,
) {
    if click.button != PointerButton::Primary {
        return;
    }
    let (inventory, crafter) = *player;
    match craft(inventory, window.chosen, crafter.0, None) {
        Ok(_) => {
            orders.write(PlayerCommand::Craft(window.chosen));
        }
        Err(Refusal::FullBag) => {
            notices.write(FULL_BAG);
        }
        Err(Refusal::MissingMaterials | Refusal::NoRecipe) => {}
    }
}
