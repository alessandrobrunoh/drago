//! The squares of the potion and of the food, after those of the spells.

use bevy::{prelude::*, ui::UiGlobalTransform, window::PrimaryWindow};

use super::{
    layout::spawn_slot,
    tips::{Tip, TipText, TipTitle},
    update::countdown,
};
use crate::{
    combat::{cast::Cooldowns, fight::InCombat, spells::StatusId},
    input::Pointer,
    items::{catalog::Slot, inventory::Inventory},
    keys::Action,
    mounts::Riding,
    online::LocalPlayer,
    render::{
        atlas::{Atlas, Sheet, item_icon},
        frames,
    },
    settings::Settings,
    ui::{EDGE, ICON, SLOT, label, set_text, shown},
};

/// The colour of an icon that cannot be used now.
const UNUSABLE: Color = Color::srgb(0.45, 0.45, 0.45);

#[derive(Component, Clone, Copy)]
pub(super) struct ConsumableSlot(Slot);
#[derive(Component)]
pub(super) struct ConsumableIcon(Slot);
#[derive(Component)]
pub(super) struct ConsumableShade(Slot);
#[derive(Component)]
pub(super) struct ConsumableTime(Slot);
#[derive(Component)]
pub(super) struct ConsumableCount(Slot);

const SLOTS: [(Slot, Action); 2] = [(Slot::Potion, Action::Potion), (Slot::Food, Action::Food)];

pub(super) fn spawn(parent: &mut ChildSpawnerCommands, atlas: &Atlas) {
    parent.spawn((
        Node {
            width: px(14),
            ..default()
        },
        Pickable::IGNORE,
    ));
    for (slot, action) in SLOTS {
        let icon = atlas.picture(Sheet::Effects, &frames::SPELL_ICONS[0][0]);
        let marks = (
            ConsumableSlot(slot),
            (ConsumableIcon(slot), icon),
            ConsumableShade(slot),
            ConsumableTime(slot),
        );
        spawn_slot(parent, atlas, action, marks).with_child((
            Node {
                position_type: PositionType::Absolute,
                right: px(4),
                bottom: px(-2),
                ..default()
            },
            Pickable::IGNORE,
            children![(ConsumableCount(slot), label(atlas, "", 24.0, Color::WHITE))],
        ));
    }
}

type Owner = (
    &'static Inventory,
    &'static Cooldowns,
    Has<Riding>,
    Has<InCombat>,
);

pub(super) fn update(
    player: Single<Owner, With<LocalPlayer>>,
    mut slots: Query<(&ConsumableSlot, &mut BackgroundColor, &mut BorderColor)>,
    mut icons: Query<(&ConsumableIcon, &mut ImageNode, &mut Visibility)>,
    mut shades: Query<(&ConsumableShade, &mut Node)>,
    mut times: Query<(&ConsumableTime, &mut Text), Without<ConsumableCount>>,
    mut counts: Query<(&ConsumableCount, &mut Text)>,
) {
    let (inventory, cooldowns, is_riding, is_fighting) = *player;
    for (slot, mut background, mut border) in &mut slots {
        let is_worn = inventory.equipped(slot.0).is_some();
        let alpha = if is_worn { 1.0 } else { 0.45 };
        background.set_if_neq(BackgroundColor(SLOT.with_alpha(alpha)));
        border.set_if_neq(BorderColor::all(EDGE.with_alpha(alpha)));
    }
    for (icon, mut image, mut visibility) in &mut icons {
        let worn = inventory.equipped(icon.0);
        visibility.set_if_neq(shown(worn.is_some()));
        let Some(worn) = worn else {
            continue;
        };
        let rect = item_icon(worn.id).rect();
        if image.rect != Some(rect) {
            image.rect = Some(rect);
        }
        let is_unusable = match icon.0 {
            Slot::Food => is_fighting,
            _ => is_riding && worn.id.def().gives.is_none(),
        };
        let color = if is_unusable { UNUSABLE } else { Color::WHITE };
        if image.color != color {
            image.color = color;
        }
    }
    // Only a potion that casts has to be waited for.
    let spell = inventory.potion_spell(false);
    let left = |slot: Slot| {
        spell
            .filter(|_| slot == Slot::Potion)
            .map_or((0.0, 0.0), |spell| {
                (cooldowns.remaining(spell), cooldowns.share_left(spell))
            })
    };
    for (shade, mut node) in &mut shades {
        let height = px((left(shade.0).1 * ICON).ceil());
        if node.height != height {
            node.height = height;
        }
    }
    for (time, mut text) in &mut times {
        set_text(&mut text, countdown(left(time.0).0));
    }
    for (count, mut text) in &mut counts {
        let worn = inventory.equipped(count.0);
        let value = worn.map_or_else(String::new, |worn| worn.count.to_string());
        set_text(&mut text, value);
    }
}

/// Like the tips of the spells, and in the same window: it comes after them.
pub(super) fn update_tip(
    window: Single<&Window, With<PrimaryWindow>>,
    pointer: Res<Pointer>,
    settings: Res<Settings>,
    player: Single<&Inventory, With<LocalPlayer>>,
    icons: Query<(&ConsumableSlot, &ComputedNode, &UiGlobalTransform)>,
    mut tip: Single<&mut Visibility, With<Tip>>,
    mut title: Single<&mut Text, With<TipTitle>>,
    mut text: Single<&mut Text, (With<TipText>, Without<TipTitle>)>,
) {
    let Some(mouse) = window
        .physical_cursor_position()
        .filter(|_| !pointer.is_on_interface)
    else {
        return;
    };
    let Some(slot) = icons
        .iter()
        .find(|(_, node, place)| node.contains_point(**place, mouse))
        .map(|(slot, ..)| slot.0)
    else {
        return;
    };
    let Some(worn) = player.equipped(slot) else {
        return;
    };
    let Some((_, action)) = SLOTS.into_iter().find(|(of, _)| *of == slot) else {
        return;
    };
    let def = worn.id.def();
    let description = match def.gives.map(StatusId::def) {
        Some(status) => format!("{}: {}", status.name, status.describe()),
        None => player
            .potion_spell(false)
            .map_or_else(String::new, |spell| spell.def().describe()),
    };
    tip.set_if_neq(Visibility::Visible);
    let key = settings.keys.label(action);
    set_text(&mut title, format!("{key}   {}", def.name));
    set_text(&mut text, description);
}
