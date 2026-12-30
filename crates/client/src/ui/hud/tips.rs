//! What a spell of the bar does, with the mouse over it.

use bevy::{picking::hover::HoverMap, prelude::*, ui::UiGlobalTransform, window::PrimaryWindow};
use crate::ui::item_card::{DetailSpell, SpellButton};

use super::SpellIcon;
use crate::{
    input::Pointer,
    items::inventory::Inventory,
    keys::Action,
    mounts::Riding,
    online::LocalPlayer,
    render::atlas::Atlas,
    settings::Settings,
    ui::{GOLD, INK, TEXT, label, panel, set_text, shown, style::Surface},
};

const WIDTH: f32 = 340.0;
/// Right above the bar of the health.
const BOTTOM: f32 = 124.0;
/// Between the tip of a card and what it explains, or the border of the screen.
const GAP: f32 = 8.0;

/// Centred above the bar, where the tips of its spells are.
fn above_bar() -> Node {
    Node {
        position_type: PositionType::Absolute,
        bottom: px(BOTTOM),
        width: percent(100),
        justify_content: JustifyContent::Center,
        ..default()
    }
}

/// Beside the hovered `icon` of a card, and outside `block`, which holds all its
/// spells: on the side where there is room, the one nearer to the icon if both
/// have it. It grows away from the nearer of the top and the bottom of the
/// screen, so that it stays whole however long its words are.
fn beside(icon: Rect, block: Rect, screen: Vec2) -> Node {
    let left_room = block.min.x - 2.0 * GAP;
    let right_room = screen.x - block.max.x - 2.0 * GAP;
    let is_right = match (left_room >= WIDTH, right_room >= WIDTH) {
        (true, true) => block.max.x - icon.max.x <= icon.min.x - block.min.x,
        (false, false) => right_room >= left_room,
        (_, fits_right) => fits_right,
    };
    let room = if is_right { right_room } else { left_room };
    // Very narrow only on a screen smaller than any the game is made for.
    let width = room.clamp(WIDTH * 0.6, WIDTH);
    let left = if is_right {
        block.max.x + GAP
    } else {
        block.min.x - GAP - width
    };
    let mut node = Node {
        position_type: PositionType::Absolute,
        left: px(left.min(screen.x - width - GAP).max(GAP)),
        width: px(width),
        ..default()
    };
    if icon.center().y < screen.y * 0.5 {
        node.top = px(icon.min.y.max(GAP));
    } else {
        node.bottom = px((screen.y - icon.max.y).max(GAP));
    }
    node
}

/// Where a node is, in the pixels of the interface.
fn area(node: &ComputedNode, place: &UiGlobalTransform) -> Rect {
    let scale = node.inverse_scale_factor();
    Rect::from_center_size(place.translation * scale, node.size() * scale)
}

#[derive(Component)]
pub(super) struct Tip;
#[derive(Component)]
pub(super) struct TipTitle;
#[derive(Component)]
pub(super) struct TipText;

pub(super) fn spawn(hud: &mut ChildSpawnerCommands, atlas: &Atlas) {
    hud.spawn((
        Tip,
        above_bar(),
        Visibility::Hidden,
        GlobalZIndex(9),
        Pickable::IGNORE,
    ))
    .with_children(|place| {
        place
            .spawn((
                panel(Node {
                    width: px(WIDTH),
                    max_width: percent(100),
                    ..default()
                }),
                Pickable::IGNORE,
            ))
            .with_children(|tip| {
                tip.spawn((
                    Node {
                        padding: UiRect::axes(px(10), px(5)),
                        ..default()
                    },
                    Surface::Ribbon,
                    BackgroundColor(INK),
                    Pickable::IGNORE,
                ))
                .with_child((TipTitle, label(atlas, "", 26.0, GOLD)));
                tip.spawn((TipText, label(atlas, "", 18.0, TEXT)));
            });
    });
}

/// The slots let the clicks through to the world, so nobody tells when the mouse
/// is over them: here it is compared with their place.
pub(super) fn update_tip(
    window: Single<&Window, With<PrimaryWindow>>,
    pointer: Res<Pointer>,
    settings: Res<Settings>,
    player: Single<(&Inventory, Has<Riding>), With<LocalPlayer>>,
    icons: Query<(&SpellIcon, &ComputedNode, &UiGlobalTransform)>,
    hovered: Res<HoverMap>,
    buttons: Query<(
        &SpellButton,
        &DetailSpell,
        &ComputedNode,
        &UiGlobalTransform,
        &ChildOf,
    )>,
    rows: Query<(&ComputedNode, &UiGlobalTransform)>,
    scale: Res<UiScale>,
    tip: Single<(&mut Visibility, &mut Node), With<Tip>>,
    mut title: Single<&mut Text, With<TipTitle>>,
    mut text: Single<&mut Text, (With<TipText>, Without<TipTitle>)>,
) {
    let (inventory, is_riding) = *player;
    let (mut tip, mut place) = tip.into_inner();
    if let Some((spell, detail, node, at, _)) = hovered
        .values()
        .flat_map(|hits| hits.keys())
        .find_map(|entity| buttons.get(*entity).ok())
    {
        let key = settings.keys.label(Action::Spell(detail.0));
        let def = spell.0.runic_def(detail.1);
        let icon = area(node, at);
        // From the key of the rows to the last icon of the longest one.
        let mut block = icon;
        for (_, _, node, at, row) in &buttons {
            block = block.union(area(node, at));
            if let Ok((node, at)) = rows.get(row.parent()) {
                block.min.x = block.min.x.min(area(node, at).min.x);
            }
        }
        place.set_if_neq(beside(icon, block, window.size() / scale.0));
        tip.set_if_neq(Visibility::Visible);
        set_text(&mut title, format!("{key}   {}", def.name));
        set_text(&mut text, def.describe());
        return;
    }
    place.set_if_neq(above_bar());
    let mouse = window
        .physical_cursor_position()
        .filter(|_| !pointer.is_on_interface);
    let spell = mouse.and_then(|mouse| {
        let (icon, ..) = icons
            .iter()
            .find(|(_, node, place)| node.contains_point(**place, mouse))?;
        Some((icon.0, inventory.spell(icon.0, is_riding)?))
    });
    tip.set_if_neq(shown(spell.is_some()));
    if let Some((key, spell)) = spell {
        let key = settings.keys.label(Action::Spell(key));
        let def = spell.runic_def(inventory.weapon_rune(is_riding));
        set_text(&mut title, format!("{key}   {}", def.name));
        set_text(&mut text, def.describe());
    }
}
