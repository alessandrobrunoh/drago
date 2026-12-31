//! The weapon in hand and what is about to give up, with their durability, and
//! the warnings when it goes too low.

use bevy::{platform::collections::HashMap, prelude::*};

use crate::{
    input::Notice,
    items::{
        catalog::{ItemId, Slot},
        durability::{RUNE_BREAKS, SPENT, WARNINGS, warning_passed},
        inventory::{Inventory, Item},
    },
    online::LocalPlayer,
    render::atlas::{Atlas, Sheet, item_icon},
    state::AppState,
    ui::{INK, SLOT, durability_bar::durability_bar, runic::rune_badge},
};

/// Seconds an icon flashes after a warning, and how often it does in a second.
const FLASH_TIME: f32 = 4.0;
const FLASHES: f32 = 3.0;
const SIZE: f32 = 44.0;

const SLOTS: [Slot; 4] = [Slot::Weapon, Slot::Helmet, Slot::Armor, Slot::Shoes];

#[derive(Component)]
pub(super) struct WearRow;

#[derive(Component)]
pub(super) struct WearIcon(Slot);

pub(super) fn spawn_wear(mut commands: Commands) {
    commands.spawn((
        WearRow,
        Node {
            position_type: PositionType::Absolute,
            left: percent(50),
            // Beside the bar of the health.
            margin: px(196).left(),
            bottom: px(82),
            column_gap: px(4),
            ..default()
        },
        Pickable::IGNORE,
        GlobalZIndex(3),
        DespawnOnExit(AppState::Playing),
    ));
}

/// What was worn at the last look, to see what went below a warning.
#[derive(Default)]
pub(super) struct Seen {
    worn: HashMap<Slot, (ItemId, u16)>,
    flashing: HashMap<Slot, f32>,
}

pub(super) fn update_wear(
    mut commands: Commands,
    time: Res<Time>,
    atlas: Res<Atlas>,
    player: Single<Ref<Inventory>, With<LocalPlayer>>,
    row: Query<(Entity, Ref<WearRow>)>,
    mut icons: Query<(&WearIcon, &mut BackgroundColor)>,
    mut notices: MessageWriter<Notice>,
    mut seen: Local<Seen>,
) {
    for left in seen.flashing.values_mut() {
        *left = (*left - time.delta_secs()).max(0.0);
    }
    let Ok((row, added)) = row.single() else {
        return;
    };
    if player.is_changed() || added.is_added() {
        commands.entity(row).despawn_children();
        for slot in SLOTS {
            let Some(item) = player.equipped(slot).filter(Item::has_wear) else {
                seen.worn.remove(&slot);
                continue;
            };
            let before = seen.worn.insert(slot, (item.id, item.durability));
            if let Some((id, before)) = before
                && id == item.id
                && let Some(text) = warning(&item, before)
            {
                notices.write(Notice(text));
                seen.flashing.insert(slot, FLASH_TIME);
            }
            // The weapon is always there, the clothes only when they need care.
            if slot == Slot::Weapon || item.durability < WARNINGS[0] {
                let mut icon = commands.spawn((
                    ChildOf(row),
                    WearIcon(slot),
                    Node {
                        width: px(SIZE),
                        height: px(SIZE),
                        padding: px(3).all(),
                        border_radius: BorderRadius::px(12.0, 12.0, 12.0, 12.0),
                        ..default()
                    },
                    BackgroundColor(INK.with_alpha(0.88)),
                    Pickable::IGNORE,
                    children![
                        (
                            Node {
                                width: percent(100),
                                height: percent(100),
                                ..default()
                            },
                            atlas.picture(Sheet::Icons, item_icon(item.id)),
                            Pickable::IGNORE,
                        ),
                        durability_bar(item.durability),
                    ],
                ));
                if let Some(rune) = item.rune {
                    icon.with_child(rune_badge(&atlas, rune, item.rune_broken, 22.0));
                }
            }
        }
    }
    for (icon, mut color) in &mut icons {
        let left = seen.flashing.get(&icon.0).copied().unwrap_or_default();
        let is_lit = left > 0.0 && (left * FLASHES).fract() > 0.5;
        let wanted = if is_lit {
            SLOT.lighter(0.5)
        } else {
            INK.with_alpha(0.88)
        };
        if color.0 != wanted {
            color.0 = wanted;
        }
    }
}

/// What to say about an item that was at `before` and is lower now.
fn warning(item: &Item, before: u16) -> Option<&'static str> {
    let is_weapon = item.def().slot == Some(Slot::Weapon);
    if before > SPENT && item.is_spent() {
        return Some(if is_weapon {
            "L'arma è inutilizzabile: va riparata"
        } else {
            "Un pezzo di armatura è inutilizzabile: va riparato"
        });
    }
    let level = warning_passed(before, item.durability)?;
    Some(match (is_weapon, level) {
        (true, RUNE_BREAKS) if item.rune.is_some() => "Arma sotto il 15%: la runa è distrutta",
        (true, RUNE_BREAKS) => "Arma sotto il 15%: riparala",
        (true, level) if level > RUNE_BREAKS => "Arma sotto il 25%: riparala presto",
        (true, _) => "Arma sotto il 5%: sta per diventare inutilizzabile",
        (false, RUNE_BREAKS) => "Armatura sotto il 15%: riparala",
        (false, level) if level > RUNE_BREAKS => "Armatura sotto il 25%: riparala presto",
        (false, _) => "Armatura sotto il 5%: sta per diventare inutilizzabile",
    })
}
