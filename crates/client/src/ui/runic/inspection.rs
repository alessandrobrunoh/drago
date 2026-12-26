//! Public equipment and spell inspection for the selected character.

use bevy::prelude::*;

use super::rune_name;
use crate::{
    actors::{
        ActorKind,
        player::{PlayerCommand, PublicInspection},
    },
    combat::spells::SpellId,
    items::catalog::{ItemId, Rune, Slot},
    online::LocalPlayer,
    render::atlas::{Atlas, Sheet, item_icon, rune_color, rune_icon, spell_icon},
    selection::Selection,
    state::AppState,
    ui::{EDGE, GOLD, INK, MUTED, PANEL, SLOT, TEXT, label, panel, text_button},
};

#[derive(Resource, Default)]
pub(super) struct InspectionView {
    requested: Option<Entity>,
    requested_sent: bool,
    target: Option<Entity>,
    equipment: Vec<InspectedItem>,
    spells_open: bool,
}

/// A local copy prevents a late reply for another target replacing this panel.
#[derive(Clone)]
struct InspectedItem {
    slot: Slot,
    item: ItemId,
    rune: Option<Rune>,
    spells: Vec<SpellId>,
}

#[derive(Component)]
struct InspectionRoot;

pub(super) fn reset(mut view: ResMut<InspectionView>) {
    *view = InspectionView::default();
}

pub(super) fn request(
    selection: Res<Selection>,
    time: Res<Time>,
    player: Single<Entity, With<LocalPlayer>>,
    mut view: ResMut<InspectionView>,
    mut orders: MessageWriter<PlayerCommand>,
    mut last_request: Local<Option<f64>>,
) {
    if selection.is_changed() && view.requested != selection.0 {
        view.requested = selection.0.filter(|target| *target != *player);
        view.requested_sent = false;
        view.target = None;
        view.equipment.clear();
        view.spells_open = false;
    }
    let now = time.elapsed_secs_f64();
    if !view.requested_sent && last_request.is_none_or(|last| now - last >= 0.5) {
        if let Some(target) = view.requested {
            orders.write(PlayerCommand::Inspect(target));
            *last_request = Some(now);
            view.requested_sent = true;
        }
    }
}

pub(super) fn receive(
    mut responses: MessageReader<PublicInspection>,
    mut view: ResMut<InspectionView>,
) {
    for response in responses.read() {
        if Some(response.target) != view.requested || !view.requested_sent {
            continue;
        }
        view.target = Some(response.target);
        view.equipment = response
            .equipment
            .iter()
            .map(|item| InspectedItem {
                slot: item.slot,
                item: item.item,
                rune: item.rune,
                spells: item.spells.clone(),
            })
            .collect();
    }
}

pub(super) fn rebuild(
    mut commands: Commands,
    atlas: Res<Atlas>,
    mut view: ResMut<InspectionView>,
    kinds: Query<&ActorKind>,
    current: Query<Entity, With<InspectionRoot>>,
) {
    if !view.is_changed() {
        return;
    }
    for entity in &current {
        commands.entity(entity).despawn();
    }
    let Some(target) = view.requested else {
        return;
    };
    let name = kinds
        .get(target)
        .map_or("Avventuriero", |kind| kind.def().name);
    let is_ready = view.target == Some(target);
    let equipment = view.equipment.clone();
    let spells_open = view.spells_open;
    commands
        .spawn((
            InspectionRoot,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            GlobalZIndex(20),
            Pickable::IGNORE,
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|anchor| {
            anchor
                .spawn(panel(Node {
                    width: px(440),
                    min_height: px(210),
                    ..default()
                }))
                .with_children(|card| {
                    card.spawn((
                        Node {
                            align_items: AlignItems::Center,
                            column_gap: px(8),
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .with_children(|header| {
                        header.spawn((
                            Node {
                                flex_grow: 1.0,
                                ..default()
                            },
                            label(&atlas, name, 32.0, GOLD),
                        ));
                        text_button(header, &atlas, "X", SLOT).observe(
                            |_: On<PointerClick>, mut selection: ResMut<Selection>| {
                                selection.0 = None;
                            },
                        );
                    });
                    if !is_ready {
                        card.spawn(label(
                            &atlas,
                            "Attendo i dati pubblici dell'equipaggiamento…",
                            19.0,
                            MUTED,
                        ));
                    } else {
                        card.spawn(label(&atlas, "Equipaggiamento", 19.0, MUTED));
                        for equipped in &equipment {
                            card.spawn((
                                Node {
                                    align_items: AlignItems::Center,
                                    column_gap: px(10),
                                    min_height: px(48),
                                    ..default()
                                },
                                Pickable::IGNORE,
                            ))
                            .with_children(|row| {
                                row.spawn((
                                    Node {
                                        width: px(44),
                                        height: px(44),
                                        ..default()
                                    },
                                    atlas.picture(Sheet::Effects, item_icon(equipped.item)),
                                    Pickable::IGNORE,
                                ));
                                row.spawn(label(
                                    &atlas,
                                    format!(
                                        "{} · {}",
                                        equipped.slot.name(),
                                        equipped.item.def().name
                                    ),
                                    20.0,
                                    TEXT,
                                ));
                                if let Some(rune) = equipped.rune {
                                    row.spawn((
                                        Node {
                                            width: px(34),
                                            height: px(34),
                                            border: px(2).all(),
                                            ..default()
                                        },
                                        BackgroundColor(INK),
                                        BorderColor::all(rune_color(rune)),
                                        atlas.picture(Sheet::Runes, rune_icon(rune)),
                                        Pickable::IGNORE,
                                    ));
                                    row.spawn(label(
                                        &atlas,
                                        rune_name(rune),
                                        18.0,
                                        rune_color(rune),
                                    ));
                                }
                            });
                        }
                        text_button(card, &atlas, "◂  Spell", SLOT).observe(
                            |_: On<PointerClick>, mut view: ResMut<InspectionView>| {
                                view.spells_open = !view.spells_open;
                            },
                        );
                        if spells_open {
                            card.spawn((
                                Node {
                                    position_type: PositionType::Absolute,
                                    right: percent(100),
                                    top: px(14),
                                    width: px(300),
                                    max_height: px(540),
                                    overflow: Overflow::scroll_y(),
                                    flex_direction: FlexDirection::Column,
                                    row_gap: px(6),
                                    padding: px(12).all(),
                                    border: px(2).all(),
                                    ..default()
                                },
                                BackgroundColor(PANEL),
                                BorderColor::all(EDGE),
                                Pickable::IGNORE,
                            ))
                            .with_children(|drawer| {
                                drawer.spawn(label(&atlas, "Spell equipaggiate", 24.0, GOLD));
                                for equipped in &equipment {
                                    if equipped.spells.is_empty() {
                                        continue;
                                    }
                                    drawer.spawn(label(
                                        &atlas,
                                        equipped.item.def().name,
                                        19.0,
                                        equipped.rune.map_or(TEXT, rune_color),
                                    ));
                                    for (index, spell) in equipped.spells.iter().enumerate() {
                                        let def = if spell.is_runic() {
                                            spell.runic_def(equipped.rune)
                                        } else {
                                            spell.def()
                                        };
                                        drawer
                                            .spawn((
                                                Node {
                                                    align_items: AlignItems::Center,
                                                    column_gap: px(6),
                                                    ..default()
                                                },
                                                Pickable::IGNORE,
                                            ))
                                            .with_children(|row| {
                                                row.spawn(label(
                                                    &atlas,
                                                    spell_key(equipped.slot, index),
                                                    16.0,
                                                    GOLD,
                                                ));
                                                row.spawn((
                                                    Node {
                                                        width: px(30),
                                                        height: px(30),
                                                        ..default()
                                                    },
                                                    atlas.picture(
                                                        Sheet::Effects,
                                                        spell_icon(*spell),
                                                    ),
                                                    Pickable::IGNORE,
                                                ));
                                                row.spawn(label(
                                                    &atlas,
                                                    format!("{} · {}", def.name, def.describe()),
                                                    16.0,
                                                    TEXT,
                                                ));
                                            });
                                    }
                                }
                            });
                        }
                    }
                });
        });
}

fn spell_key(slot: Slot, index: usize) -> &'static str {
    match (slot, index) {
        (Slot::Weapon | Slot::Mount, 0) => "Q",
        (Slot::Weapon | Slot::Mount, 1) => "W",
        (Slot::Weapon | Slot::Mount, 2) => "E",
        (Slot::Helmet, _) => "R",
        (Slot::Armor, _) => "D",
        (Slot::Shoes, _) => "F",
        _ => "·",
    }
}
