//! Inventory, chest and item details, with drag and drop.
//!
//! The windows are built again whenever their content changes. It happens a few
//! times per minute, and it keeps every slot equal to what the rules say.

use bevy::{ecs::system::SystemParam, prelude::*, window::PrimaryWindow};

use super::{
    EDGE, GOLD, ICON, INK, MUTED, SLOT, TEXT, chat::is_not_writing, label, minimap, panel,
};
use crate::{
    actors::{Speed, player::PlayerCommand},
    combat::{
        damage::{Health, Power},
        fight::InCombat,
        spells::SpellId,
    },
    config::{BAG_SLOTS, CHEST_SLOTS},
    input::Notice,
    items::{
        catalog::{ItemDef, ItemSpells, Slot},
        chest::{AtChest, Chest},
        inventory::{Inventory, Item, Place},
    },
    online::LocalPlayer,
    render::{
        DrawSet,
        atlas::{Atlas, Sheet, item_icon, spell_icon},
    },
    state::AppState,
};

const SLOT_SIZE: f32 = ICON + 6.0;
const GAP: f32 = 5.0;
const BAG_COLUMNS: usize = 6;
const CHEST_COLUMNS: usize = 3;

#[derive(Resource, Default, Debug)]
pub struct InventoryWindow {
    pub is_open: bool,
    /// Item described next to the inventory.
    pub selected: Option<Place>,
}

/// Root of all the windows.
#[derive(Component)]
struct Windows;

/// Square that holds an item, where items can be dropped.
#[derive(Component, Clone, Copy)]
pub struct ItemSlot(pub Place);

/// Copy of the icon that follows the mouse.
#[derive(Component)]
struct Ghost;

pub struct InventoryPlugin;

impl Plugin for InventoryPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<InventoryWindow>().add_systems(
            Update,
            (use_keys.run_if(is_not_writing), rebuild, follow_mouse)
                .chain()
                .after(DrawSet::Input)
                .run_if(in_state(AppState::Playing)),
        );
    }
}

pub(super) fn use_keys(
    keys: Res<ButtonInput<KeyCode>>,
    mut window: ResMut<InventoryWindow>,
    at_chest: Query<(), (With<LocalPlayer>, With<AtChest>)>,
    mut orders: MessageWriter<PlayerCommand>,
) {
    let is_open = window.is_open || !at_chest.is_empty();
    let closes = keys.just_pressed(KeyCode::Escape) || keys.just_pressed(KeyCode::KeyI);
    if is_open && closes {
        close(&mut window, &mut orders);
    } else if keys.just_pressed(KeyCode::KeyI) {
        window.is_open = true;
    }
}

fn close(window: &mut InventoryWindow, orders: &mut MessageWriter<PlayerCommand>) {
    window.is_open = false;
    window.selected = None;
    orders.write(PlayerCommand::CloseChest);
}

type Wearer<'w, 's> = Single<
    'w,
    's,
    (
        Ref<'static, Inventory>,
        &'static Health,
        Ref<'static, Power>,
        Ref<'static, Speed>,
        Has<AtChest>,
    ),
    With<LocalPlayer>,
>;

fn rebuild(
    mut commands: Commands,
    atlas: Res<Atlas>,
    window: Res<InventoryWindow>,
    chest: Res<Chest>,
    player: Wearer,
    mut was_at_chest: Local<bool>,
    drawn: Query<Entity, With<Windows>>,
) {
    let (inventory, health, power, speed, is_at_chest) = player.into_inner();
    let is_stale = window.is_changed()
        || inventory.is_changed()
        || chest.is_changed()
        || power.is_changed()
        || speed.is_changed()
        || *was_at_chest != is_at_chest;
    if !is_stale {
        return;
    }
    *was_at_chest = is_at_chest;
    for entity in &drawn {
        commands.entity(entity).despawn();
    }
    if !window.is_open && !is_at_chest {
        return;
    }
    let view = View {
        atlas: &atlas,
        inventory: &inventory,
        chest: &chest,
        selected: window.selected,
    };
    commands
        .spawn((
            Windows,
            Node {
                position_type: PositionType::Absolute,
                // Beside the map of the corner, which stays readable.
                right: px(minimap::WIDTH + 30.0),
                top: px(0),
                bottom: px(70),
                align_items: AlignItems::Center,
                column_gap: px(10),
                ..default()
            },
            Pickable::IGNORE,
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|windows| {
            if is_at_chest {
                view.chest(windows);
            }
            view.details(windows);
            view.inventory(windows, (health, &power, &speed));
        });
}

/// What is needed to draw the windows.
struct View<'a> {
    atlas: &'a Atlas,
    inventory: &'a Inventory,
    chest: &'a Chest,
    selected: Option<Place>,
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
    fn chest(&self, parent: &mut ChildSpawnerCommands) {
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

    fn inventory(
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
                                    flex_direction: FlexDirection::Column,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                Pickable::IGNORE,
                            ))
                            .with_children(|column| {
                                self.slot(column, Place::Equipped(slot));
                                column.spawn(label(self.atlas, slot.name(), 17.0, MUTED));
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

    fn details(&self, parent: &mut ChildSpawnerCommands) {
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
                let stats = [def.slot.name().to_owned(), stats(&def)].join("  ");
                panel.spawn(label(self.atlas, stats, 20.0, TEXT));
                match def.spells {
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

fn icon_node() -> Node {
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
    parts.join("  ")
}

fn paint_on_over(over: On<PointerOver>, mut slots: Query<&mut BackgroundColor>) {
    if let Ok(mut color) = slots.get_mut(over.event_target()) {
        color.0 = SLOT.lighter(0.09);
    }
}

fn paint_on_out(out: On<PointerOut>, mut slots: Query<&mut BackgroundColor>) {
    if let Ok(mut color) = slots.get_mut(out.event_target()) {
        color.0 = SLOT;
    }
}

/// Asks to move items. Whoever runs the rules has the last word.
#[derive(SystemParam)]
struct Hands<'w, 's> {
    player: Single<'w, 's, (&'static Inventory, Has<AtChest>, Has<InCombat>), With<LocalPlayer>>,
    chest: Res<'w, Chest>,
    window: ResMut<'w, InventoryWindow>,
    orders: MessageWriter<'w, PlayerCommand>,
    notices: MessageWriter<'w, Notice>,
}

impl Hands<'_, '_> {
    /// Returns whether the order was given: in combat some are not possible.
    fn order(&mut self, order: PlayerCommand) -> bool {
        let (_, _, is_fighting) = *self.player;
        if is_fighting && order.changes_equipment() {
            self.notices
                .write(Notice("In combattimento non puoi cambiare spell"));
            return false;
        }
        self.orders.write(order);
        true
    }

    /// Where it is not allowed, the item simply stays in its place.
    fn move_item(&mut self, from: Place, to: Place) {
        let (inventory, is_at_chest, _) = *self.player;
        if inventory.can_swap(from, to, is_at_chest.then_some(&*self.chest))
            && self.order(PlayerCommand::MoveItem { from, to })
        {
            self.window.selected = Some(to);
        }
    }
}

/// Left click selects an item, right click moves it where it is most useful.
fn click_slot(click: On<PointerClick>, slots: Query<&ItemSlot>, mut hands: Hands) {
    let Ok(&ItemSlot(place)) = slots.get(click.event_target()) else {
        return;
    };
    let (inventory, ..) = *hands.player;
    let Some(item) = inventory.get(place, &hands.chest) else {
        return;
    };
    match click.button {
        PointerButton::Primary => hands.window.selected = Some(place),
        PointerButton::Secondary => {
            let target = match place {
                Place::Bag(_) => Some(Place::Equipped(item.def().slot)),
                Place::Equipped(_) | Place::Chest(_) => inventory.first_free(),
            };
            if let Some(target) = target {
                hands.move_item(place, target);
            }
        }
        PointerButton::Middle => {}
    }
}

fn start_drag(
    drag: On<PointerDragStart>,
    mut commands: Commands,
    atlas: Res<Atlas>,
    slots: Query<&ItemSlot>,
    inventory: Single<&Inventory, With<LocalPlayer>>,
    chest: Res<Chest>,
) {
    let Ok(slot) = slots.get(drag.event_target()) else {
        return;
    };
    let Some(item) = inventory.get(slot.0, &chest) else {
        return;
    };
    if drag.button == PointerButton::Primary {
        commands.spawn((
            Ghost,
            Node {
                position_type: PositionType::Absolute,
                ..icon_node()
            },
            atlas.picture(Sheet::Effects, item_icon(item.id)),
            GlobalZIndex(10),
            Visibility::Hidden,
            Pickable::IGNORE,
            DespawnOnExit(AppState::Playing),
        ));
    }
}

fn drop_on_slot(drop: On<PointerDragDrop>, slots: Query<&ItemSlot>, mut hands: Hands) {
    let (Ok(from), Ok(to)) = (slots.get(drop.dropped), slots.get(drop.event_target())) else {
        return;
    };
    if drop.button == PointerButton::Primary {
        hands.move_item(from.0, to.0);
    }
}

fn follow_mouse(
    mut commands: Commands,
    mouse: Res<ButtonInput<MouseButton>>,
    window: Single<&Window, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    mut ghosts: Query<(Entity, &mut Node, &mut Visibility), With<Ghost>>,
) {
    for (entity, mut node, mut visibility) in &mut ghosts {
        if !mouse.pressed(MouseButton::Left) {
            commands.entity(entity).despawn();
        } else if let Some(cursor) = window.cursor_position() {
            let corner = cursor / scale.0 - ICON / 2.0;
            node.left = px(corner.x);
            node.top = px(corner.y);
            visibility.set_if_neq(Visibility::Inherited);
        }
    }
}
