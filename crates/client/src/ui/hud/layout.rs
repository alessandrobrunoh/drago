//! Places the pieces on the screen, once.

use bevy::prelude::*;

use super::{
    BagText, CallBar, CallFill, CallText, DangerBand, DragonBar, DragonName, DragonReturn,
    FightText, HealthFill, HealthNotches, HealthText, MountHint, MountIcon, MountShade, MountSlot,
    MountTime, NoticeText, RING, SpellBlock, SpellCasts, SpellFlash, SpellGlow, SpellIcon,
    SpellRune, SpellShade, SpellSlot, SpellTime, SpellWindow, Subject, ZoneHint, ZoneName,
    consumables, tips,
};
use crate::{
    actors::ActorKind,
    items::{
        catalog::{ItemId, Rune},
        inventory::SpellKey,
    },
    keys::{Action, KeyText},
    net::Online,
    render::{
        atlas::{Atlas, Sheet, item_icon},
        frames,
    },
    state::AppState,
    ui::{
        GOLD, GREEN, ICON, INK, MUTED, RED, SADDLE, SLOT, TEXT, label, minimap,
        runic::rune_badge,
        statuses,
        style::{INNER, Surface, clock, notches},
    },
};

/// Lighter upper part of a bar.
const BAND: f32 = 5.0;

const HEALTH_WIDTH: f32 = 372.0;

const CALL_WIDTH: f32 = 240.0;

/// Wider, it would touch the badge of who is selected.
const DRAGON_WIDTH: f32 = 440.0;

/// The bands of danger start together from the border of the screen, so the red
/// is stronger there and fades towards the middle.
const DANGER_BANDS: [f32; 4] = [6.0, 14.0, 24.0, 36.0];

fn row(gap: f32) -> Node {
    Node {
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        column_gap: px(gap),
        ..default()
    }
}

fn column(gap: f32) -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(gap),
        ..default()
    }
}

pub(super) fn spawn_hud(mut commands: Commands, atlas: Res<Atlas>, online: Option<Res<Online>>) {
    let is_online = online.is_some();
    let help = KeyText::new(move |keys| {
        let bag = keys.label(Action::Bag);
        if is_online {
            let people = keys.label(Action::People);
            let guild = keys.label(Action::Guild);
            format!(
                "{bag}: inventario   {guild}: gilda\nInvio: chat   Esc: opzioni\n{people}: chi gioca"
            )
        } else {
            format!("{bag}: inventario   Invio: comandi\nEsc: opzioni")
        }
    });
    let screen = Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        ..default()
    };
    commands
        .spawn((
            screen.clone(),
            Pickable::IGNORE,
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|hud| {
            for thickness in DANGER_BANDS {
                hud.spawn((
                    DangerBand,
                    Node {
                        border: px(thickness).all(),
                        ..screen.clone()
                    },
                    BorderColor::default(),
                    Visibility::Hidden,
                    Pickable::IGNORE,
                ));
            }
            spawn_zone(hud, &atlas, help);
            spawn_dragon(hud, &atlas);
            spawn_player(hud, &atlas);
            tips::spawn(hud, &atlas);
        });
}

fn spawn_zone(hud: &mut ChildSpawnerCommands, atlas: &Atlas, help: KeyText) {
    hud.spawn((
        Node {
            position_type: PositionType::Absolute,
            // Right above the small map, and as wide.
            right: px(14),
            bottom: px(16.0 + minimap::HEIGHT + 6.0),
            width: px(minimap::WIDTH),
            flex_direction: FlexDirection::Column,
            row_gap: px(8),
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_children(|side| {
        side.spawn((
            Node {
                padding: UiRect::axes(px(10), px(7)),
                flex_direction: FlexDirection::Column,
                ..default()
            },
            // Dark enough to read over grass and trees.
            Surface::Trim,
            BackgroundColor(INK.with_alpha(0.9)),
            Pickable::IGNORE,
        ))
        .with_children(|corner| {
            corner.spawn((ZoneName, label(atlas, "", 26.0, GOLD)));
            corner.spawn((ZoneHint, label(atlas, "", 18.0, TEXT)));
            corner.spawn((BagText, label(atlas, "", 18.0, MUTED)));
            corner.spawn((help, label(atlas, "", 18.0, MUTED)));
        });
    });
}

fn spawn_dragon(hud: &mut ChildSpawnerCommands, atlas: &Atlas) {
    let top = Node {
        position_type: PositionType::Absolute,
        top: px(14),
        width: percent(100),
        ..column(4.0)
    };
    hud.spawn((DragonBar, top.clone(), Visibility::Hidden, Pickable::IGNORE))
        .with_children(|top| {
            let name = ActorKind::Dragon.def().name;
            top.spawn((
                statuses::TopCentre,
                Node {
                    width: px(DRAGON_WIDTH),
                    max_width: percent(100),
                    justify_content: JustifyContent::Center,
                    padding: px(4).vertical(),
                    ..default()
                },
                Surface::Ribbon,
                BackgroundColor(INK),
                Pickable::IGNORE,
            ))
            .with_child((DragonName, label(atlas, name, 26.0, GOLD)));
            spawn_bar(top, Subject::Boss, DRAGON_WIDTH, 20.0, RED, None);
            top.spawn(statuses::row(Subject::Boss));
        });
    hud.spawn((top, Pickable::IGNORE)).with_child((
        DragonReturn,
        statuses::TopCentre,
        label(atlas, "", 24.0, MUTED),
    ));
}

fn spawn_player(hud: &mut ChildSpawnerCommands, atlas: &Atlas) {
    hud.spawn((
        Node {
            position_type: PositionType::Absolute,
            bottom: px(22),
            width: percent(100),
            ..column(7.0)
        },
        Pickable::IGNORE,
    ))
    .with_children(|bottom| {
        // The highest one, so that it moves nothing when it comes and goes.
        spawn_call(bottom, atlas);
        bottom.spawn((NoticeText(0.0), label(atlas, "", 26.0, GOLD)));
        bottom.spawn((
            FightText,
            label(atlas, "In combattimento", 20.0, RED.lighter(0.15)),
            Visibility::Hidden,
        ));
        spawn_bar(
            bottom,
            Subject::Player,
            HEALTH_WIDTH,
            24.0,
            GREEN,
            Some(atlas),
        );
        bottom
            .spawn((row(6.0), Pickable::IGNORE))
            .with_children(|spells| {
                spawn_mount(spells, atlas);
                for key in SpellKey::ALL {
                    // The weapon's spells stand apart from the others: each
                    // space goes away with the spell next to it.
                    if matches!(key, SpellKey::Q | SpellKey::R) {
                        spells.spawn((
                            SpellSlot(key),
                            Node {
                                width: px(14),
                                ..default()
                            },
                            Pickable::IGNORE,
                        ));
                    }
                    spawn_spell(spells, atlas, key);
                }
                consumables::spawn(spells, atlas);
            });
    });
}

/// Keep the entire fill and shield inside the four-pixel frame, even at 1 HP.
fn track(
    parent: &mut ChildSpawnerCommands,
    width: f32,
    height: f32,
    marker: impl Bundle,
    display: Display,
    fill: impl FnOnce(&mut ChildSpawnerCommands),
) {
    parent
        .spawn((
            marker,
            Node {
                display,
                width: px(width),
                max_width: percent(100),
                height: px(height),
                padding: px(4).all(),
                ..default()
            },
            Surface::Trim,
            BackgroundColor(INK),
            Pickable::IGNORE,
        ))
        .with_children(|frame| {
            frame
                .spawn((
                    Node {
                        width: percent(100),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(fill);
        });
}

fn spawn_bar(
    parent: &mut ChildSpawnerCommands,
    owner: Subject,
    width: f32,
    height: f32,
    color: Color,
    text: Option<&Atlas>,
) {
    track(parent, width, height, (), Display::Flex, |bar| {
        bar.spawn((
            HealthFill(owner),
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: percent(100),
                height: percent(100),
                border: px(BAND).top(),
                border_radius: INNER,
                ..default()
            },
            BackgroundColor(color),
            BorderColor::all(color.lighter(0.12)),
            Pickable::IGNORE,
        ));
        bar.spawn(statuses::shield(owner));
        bar.spawn((HealthNotches(owner), notches()));
        if let Some(atlas) = text {
            bar.spawn((HealthText, label(atlas, "", 21.0, TEXT)));
        }
    });
}

/// How long an animal takes to come, only while it is on its way.
fn spawn_call(parent: &mut ChildSpawnerCommands, atlas: &Atlas) {
    track(parent, CALL_WIDTH, 24.0, CallBar, Display::None, |bar| {
        bar.spawn((
            CallFill,
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                height: percent(100),
                border: px(BAND).top(),
                border_radius: INNER,
                ..default()
            },
            BackgroundColor(SADDLE),
            BorderColor::all(SADDLE.lighter(0.12)),
            Pickable::IGNORE,
        ));
        bar.spawn((CallText, label(atlas, "", 20.0, TEXT)));
    });
}

fn spawn_mount(parent: &mut ChildSpawnerCommands, atlas: &Atlas) {
    let icon = atlas.picture(Sheet::Icons, item_icon(ItemId::Horse));
    let marks = (MountSlot, (MountIcon, icon), MountShade, MountTime);
    spawn_slot(parent, atlas, Action::Mount, ITEM, marks).with_child((
        MountHint,
        Node {
            position_type: PositionType::Absolute,
            width: px(ICON),
            bottom: px(-2),
            justify_content: JustifyContent::Center,
            ..default()
        },
        Visibility::Hidden,
        Pickable::IGNORE,
        children![label(atlas, "Smonta", 19.0, TEXT)],
    ));
}

fn spawn_spell(parent: &mut ChildSpawnerCommands, atlas: &Atlas, key: SpellKey) {
    let icon = atlas.picture(Sheet::Icons, &frames::SPELL_ICONS[0][0]);
    let marks = (
        SpellSlot(key),
        (SpellIcon(key), icon),
        SpellShade(key),
        SpellTime(key),
    );
    let mut slot = spawn_slot(parent, atlas, Action::Spell(key), ICON, marks);
    slot.with_child((
        SpellFlash {
            key,
            last: None,
            left: 0.0,
        },
        cover(),
        BackgroundColor(Color::NONE),
        Pickable::IGNORE,
    ));
    slot.with_child((
        SpellGlow(key),
        Node {
            border: px(4).all(),
            ..cover()
        },
        BackgroundColor(Color::NONE),
        BorderColor::all(Color::NONE),
        Visibility::Hidden,
        Pickable::IGNORE,
    ));
    // An arc along the border of the disc, that gets shorter.
    slot.with_child((
        SpellWindow(key),
        Node {
            border: px(5).all(),
            ..cover()
        },
        BorderGradient::default(),
        Pickable::IGNORE,
    ));
    slot.with_child((
        Node {
            position_type: PositionType::Absolute,
            left: px(4),
            top: px(-2),
            ..default()
        },
        Pickable::IGNORE,
        children![(SpellCasts(key), label(atlas, "", 24.0, Color::WHITE))],
    ));
    slot.with_child((
        SpellRune(key),
        rune_badge(atlas, Rune::Fire, false, 20.0),
        Visibility::Hidden,
    ));
    // What keeps the spell from starting, in a corner of the slot.
    slot.with_child((
        SpellBlock(key),
        BackgroundColor(INK),
        Node {
            position_type: PositionType::Absolute,
            right: px(-2),
            bottom: px(-2),
            width: px(24),
            height: px(24),
            border_radius: BorderRadius::MAX,
            ..default()
        },
        atlas.picture(Sheet::Icons, &frames::SPELL_ICONS[0][0]),
        Visibility::Hidden,
        Pickable::IGNORE,
    ));
}

/// A disc over the whole icon of a slot.
fn cover() -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(0),
        top: px(0),
        width: px(ICON),
        height: px(ICON),
        border_radius: BorderRadius::MAX,
        ..default()
    }
}

/// Side of the picture of an item, that has no ground and must stay whole
/// inside the disc.
pub(super) const ITEM: f32 = 44.0;

/// A round key with its icon, a shade that closes like a clock and the seconds
/// left. An icon as large as the disc is cut by it.
pub(super) fn spawn_slot<'a>(
    parent: &'a mut ChildSpawnerCommands,
    atlas: &Atlas,
    action: Action,
    side: f32,
    (frame, icon, shade, time): (impl Bundle, impl Bundle, impl Bundle, impl Bundle),
) -> EntityCommands<'a> {
    let picture = if side < ICON {
        let inset = px((ICON - side) / 2.0);
        Node {
            left: inset,
            top: inset,
            width: px(side),
            height: px(side),
            border_radius: BorderRadius::ZERO,
            ..cover()
        }
    } else {
        cover()
    };
    let mut slot = parent.spawn((
        frame,
        Node {
            width: px(ICON + 6.0),
            height: px(ICON + 6.0),
            border: px(3).all(),
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BackgroundColor(SLOT),
        BorderColor::all(RING),
        Outline::new(px(2), px(0), INK.with_alpha(0.85)),
        Pickable::IGNORE,
    ));
    slot.with_children(|slot| {
        slot.spawn((icon, picture, Pickable::IGNORE));
        slot.spawn((shade, clock()));
        slot.spawn((
            Node {
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..cover()
            },
            Pickable::IGNORE,
        ))
        .with_child((time, label(atlas, "", 26.0, Color::WHITE)));
        slot.spawn((
            Node {
                position_type: PositionType::Absolute,
                width: px(ICON),
                height: px(18),
                bottom: px(-24),
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|place| {
            place
                .spawn((
                    Node {
                        min_width: px(22),
                        padding: px(6).horizontal(),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border_radius: INNER,
                        ..default()
                    },
                    BackgroundColor(INK.with_alpha(0.92)),
                    Pickable::IGNORE,
                ))
                .with_child((
                    KeyText::of(action),
                    label(atlas, "", 18.0, TEXT),
                    TextLayout::no_wrap(),
                ));
        });
    });
    slot
}
