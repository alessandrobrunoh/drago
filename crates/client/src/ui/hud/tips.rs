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

#[derive(Component)]
pub(super) struct Tip;
#[derive(Component)]
pub(super) struct TipTitle;
#[derive(Component)]
pub(super) struct TipText;

pub(super) fn spawn(hud: &mut ChildSpawnerCommands, atlas: &Atlas) {
    hud.spawn((
        Tip,
        Node {
            position_type: PositionType::Absolute,
            bottom: px(BOTTOM),
            width: percent(100),
            justify_content: JustifyContent::Center,
            ..default()
        },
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
    buttons: Query<(&SpellButton, &DetailSpell)>,
    tip: Single<(&mut Visibility, &mut Node), With<Tip>>,
    mut title: Single<&mut Text, With<TipTitle>>,
    mut text: Single<&mut Text, (With<TipText>, Without<TipTitle>)>,
) {
    let (inventory, is_riding) = *player;
    let (mut tip, mut place) = tip.into_inner();
    if let Some((spell, detail)) = hovered.values().flat_map(|hits| hits.keys())
        .find_map(|entity| buttons.get(*entity).ok())
    {
        let key = settings.keys.label(Action::Spell(detail.0));
        let def = spell.0.runic_def(detail.1);
        // Keep the hovered choices visible even when the player drags the card.
        place.justify_content = if window.cursor_position().is_some_and(|p| p.x < window.width() * 0.5) {
            JustifyContent::End
        } else {
            JustifyContent::Start
        };
        tip.set_if_neq(Visibility::Visible);
        set_text(&mut title, format!("{key}   {}", def.name));
        set_text(&mut text, def.describe());
        return;
    }
    if place.justify_content != JustifyContent::Center {
        place.justify_content = JustifyContent::Center;
    }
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
