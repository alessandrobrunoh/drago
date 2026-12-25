//! What the player reads while fighting: health, spells, statuses and dragon.
//! Nothing here reacts to the mouse.

use bevy::prelude::*;

use super::{
    BUFF, DEBUFF, EDGE, GOLD, GREEN, ICON, INK, MUTED, RED, SLOT, TEXT, label, set_text, shown,
};
use crate::{
    actors::{
        ActorKind, Position,
        dragon::{Dragon, DragonPhase, DragonState},
        player::Respawning,
    },
    combat::{
        cast::Cooldowns,
        damage::{Dead, Health, Shielded},
        fight::InCombat,
        status::Statuses,
    },
    config::DRAGON_RESPAWN,
    input::{Aiming, Notice},
    items::inventory::{Inventory, SpellKey},
    net::Online,
    online::LocalPlayer,
    render::{
        DrawSet,
        atlas::{Atlas, Sheet, spell_icon},
        frames,
    },
    state::AppState,
    world::{grid::Map, island::is_in_the_sky},
};

const HEALTH_WIDTH: f32 = 372.0;
const DRAGON_WIDTH: f32 = 520.0;
/// Statuses shown for each character.
const CHIPS: usize = 6;
const NOTICE_TIME: f32 = 1.6;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Owner {
    Player,
    Dragon,
}

#[derive(Component)]
struct HealthFill(Owner);
#[derive(Component)]
struct HealthText;
#[derive(Component)]
struct Chip {
    owner: Owner,
    index: usize,
}

#[derive(Component)]
struct SpellSlot(SpellKey);
#[derive(Component)]
struct SpellIcon(SpellKey);
#[derive(Component)]
struct SpellShade(SpellKey);
#[derive(Component)]
struct SpellTime(SpellKey);

#[derive(Component)]
struct DragonBar;
#[derive(Component)]
struct DragonReturn;
#[derive(Component)]
struct ZoneName;
/// Where to go; useless once arrived.
#[derive(Component)]
struct ZoneHint;
/// Shown while spells and equipment cannot change.
#[derive(Component)]
struct FightText;
#[derive(Component)]
struct NoticeText(f32);
#[derive(Component)]
struct DeathScreen;
#[derive(Component)]
struct DeathTime;

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Playing), spawn_hud)
            .add_systems(
                Update,
                (
                    update_health,
                    update_fight,
                    update_statuses,
                    update_spells,
                    update_dragon,
                    update_zone,
                    update_notice,
                    update_death,
                )
                    .after(DrawSet::Input)
                    .run_if(in_state(AppState::Playing)),
            );
    }
}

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

fn spawn_hud(mut commands: Commands, atlas: Res<Atlas>, online: Option<Res<Online>>) {
    let keys = if online.is_some() {
        "I: inventario    Invio: chat    Tab: chi gioca    Esc: impostazioni"
    } else {
        "I: inventario    Esc: impostazioni"
    };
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
            spawn_zone(hud, &atlas, keys);
            spawn_dragon(hud, &atlas);
            spawn_player(hud, &atlas);
        });
    commands
        .spawn((
            DeathScreen,
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..screen
            },
            BackgroundColor(Color::srgba(0.12, 0.02, 0.06, 0.6)),
            Visibility::Hidden,
            Pickable::IGNORE,
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|screen| {
            screen.spawn(label(&atlas, "Sei caduto", 84.0, RED));
            screen.spawn((DeathTime, label(&atlas, "", 32.0, TEXT)));
        });
}

fn spawn_zone(hud: &mut ChildSpawnerCommands, atlas: &Atlas, keys: &str) {
    hud.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(14),
            top: px(14),
            padding: UiRect::axes(px(12), px(6)),
            flex_direction: FlexDirection::Column,
            ..default()
        },
        // Dark enough to read over grass and trees.
        BackgroundColor(INK.with_alpha(0.72)),
        Pickable::IGNORE,
    ))
    .with_children(|corner| {
        corner.spawn((ZoneName, label(atlas, "", 34.0, TEXT)));
        corner.spawn((
            ZoneHint,
            label(atlas, "Segui il sentiero fino al drago", 20.0, MUTED),
        ));
        corner.spawn(label(atlas, keys, 20.0, MUTED));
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
            top.spawn(label(atlas, ActorKind::Dragon.def().name, 32.0, GOLD));
            spawn_bar(top, Owner::Dragon, DRAGON_WIDTH, 20.0, RED, None);
            spawn_chips(top, atlas, Owner::Dragon);
        });
    hud.spawn((top, Pickable::IGNORE))
        .with_child((DragonReturn, label(atlas, "", 24.0, MUTED)));
}

fn spawn_player(hud: &mut ChildSpawnerCommands, atlas: &Atlas) {
    hud.spawn((
        Node {
            position_type: PositionType::Absolute,
            bottom: px(16),
            width: percent(100),
            ..column(7.0)
        },
        Pickable::IGNORE,
    ))
    .with_children(|bottom| {
        bottom.spawn((NoticeText(0.0), label(atlas, "", 26.0, GOLD)));
        bottom.spawn((
            FightText,
            label(atlas, "In combattimento", 20.0, RED.lighter(0.15)),
            Visibility::Hidden,
        ));
        spawn_chips(bottom, atlas, Owner::Player);
        spawn_bar(
            bottom,
            Owner::Player,
            HEALTH_WIDTH,
            24.0,
            GREEN,
            Some(atlas),
        );
        bottom
            .spawn((row(6.0), Pickable::IGNORE))
            .with_children(|spells| {
                for key in SpellKey::ALL {
                    // The weapon's spells stand apart from the others.
                    if key == SpellKey::R {
                        spells.spawn((
                            Node {
                                width: px(14),
                                ..default()
                            },
                            Pickable::IGNORE,
                        ));
                    }
                    spawn_spell(spells, atlas, key);
                }
            });
    });
}

fn spawn_bar(
    parent: &mut ChildSpawnerCommands,
    owner: Owner,
    width: f32,
    height: f32,
    color: Color,
    text: Option<&Atlas>,
) {
    parent
        .spawn((
            Node {
                width: px(width),
                height: px(height),
                border: px(2).all(),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(INK),
            BorderColor::all(EDGE),
            Pickable::IGNORE,
        ))
        .with_children(|bar| {
            bar.spawn((
                HealthFill(owner),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    top: px(0),
                    width: percent(100),
                    height: percent(100),
                    border: px(4).top(),
                    ..default()
                },
                BackgroundColor(color),
                BorderColor::all(color.lighter(0.12)),
                Pickable::IGNORE,
            ));
            if let Some(atlas) = text {
                bar.spawn((HealthText, label(atlas, "", 21.0, TEXT)));
            }
        });
}

fn spawn_chips(parent: &mut ChildSpawnerCommands, atlas: &Atlas, owner: Owner) {
    parent
        .spawn((
            Node {
                min_height: px(22),
                ..row(12.0)
            },
            Pickable::IGNORE,
        ))
        .with_children(|chips| {
            for index in 0..CHIPS {
                chips.spawn((Chip { owner, index }, label(atlas, "", 20.0, TEXT)));
            }
        });
}

fn spawn_spell(parent: &mut ChildSpawnerCommands, atlas: &Atlas, key: SpellKey) {
    let cover = Node {
        position_type: PositionType::Absolute,
        width: px(ICON),
        height: px(ICON),
        ..default()
    };
    parent
        .spawn((
            SpellSlot(key),
            Node {
                width: px(ICON + 6.0),
                height: px(ICON + 6.0),
                border: px(3).all(),
                ..default()
            },
            BackgroundColor(SLOT),
            BorderColor::all(EDGE),
            Pickable::IGNORE,
        ))
        .with_children(|slot| {
            slot.spawn((
                SpellIcon(key),
                cover.clone(),
                atlas.picture(Sheet::Effects, &frames::SPELL_ICONS[0][0]),
                Pickable::IGNORE,
            ));
            slot.spawn((
                SpellShade(key),
                Node {
                    height: px(0),
                    bottom: px(0),
                    ..cover.clone()
                },
                BackgroundColor(Color::srgba(0.05, 0.04, 0.09, 0.78)),
                Pickable::IGNORE,
            ));
            slot.spawn((
                Node {
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..cover
                },
                Pickable::IGNORE,
            ))
            .with_child((SpellTime(key), label(atlas, "", 30.0, TEXT)));
            slot.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(3),
                    top: px(-4),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_child(label(atlas, key.label(), 22.0, GOLD));
        });
}

fn update_health(
    player: Single<&Health, With<LocalPlayer>>,
    dragon: Query<&Health, With<Dragon>>,
    mut fills: Query<(&HealthFill, &mut Node)>,
    mut text: Single<&mut Text, With<HealthText>>,
) {
    for (fill, mut node) in &mut fills {
        let health = match fill.0 {
            Owner::Player => Some(*player),
            Owner::Dragon => dragon.iter().next(),
        };
        let width = percent(health.map_or(0.0, Health::fraction) * 100.0);
        if node.width != width {
            node.width = width;
        }
    }
    set_text(
        &mut text,
        format!("{:.0} / {:.0}", player.current.ceil(), player.max),
    );
}

fn update_fight(
    player: Single<Has<InCombat>, With<LocalPlayer>>,
    mut text: Single<&mut Visibility, With<FightText>>,
) {
    text.set_if_neq(shown(*player));
}

fn update_statuses(
    player: Single<&Statuses, With<LocalPlayer>>,
    dragon: Query<&Statuses, With<Dragon>>,
    mut chips: Query<(&Chip, &mut Text, &mut TextColor, &mut Node)>,
) {
    for (chip, mut text, mut color, mut node) in &mut chips {
        let statuses = match chip.owner {
            Owner::Player => Some(*player),
            Owner::Dragon => dragon.iter().next(),
        };
        let status = statuses.and_then(|statuses| statuses.iter().nth(chip.index));
        // Empty places would push the others off center.
        let display = if status.is_some() {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
        if let Some(status) = status {
            let left = status.remaining.ceil();
            set_text(&mut text, format!("{} {left:.0}", status.def.name));
            let wanted = if status.def.is_debuff { DEBUFF } else { BUFF };
            color.set_if_neq(TextColor(wanted));
        }
    }
}

fn update_spells(
    aiming: Res<Aiming>,
    player: Single<(&Inventory, &Cooldowns), With<LocalPlayer>>,
    mut slots: Query<(&SpellSlot, &mut BorderColor)>,
    mut icons: Query<(&SpellIcon, &mut ImageNode, &mut Visibility)>,
    mut shades: Query<(&SpellShade, &mut Node)>,
    mut times: Query<(&SpellTime, &mut Text)>,
) {
    let (inventory, cooldowns) = *player;
    for (slot, mut border) in &mut slots {
        let spell = inventory.spell(slot.0);
        let is_aimed = spell.is_some() && spell == aiming.0;
        border.set_if_neq(BorderColor::all(if is_aimed { GOLD } else { EDGE }));
    }
    for (icon, mut image, mut visibility) in &mut icons {
        let spell = inventory.spell(icon.0);
        visibility.set_if_neq(shown(spell.is_some()));
        let rect = spell.map(|spell| spell_icon(spell).rect());
        if rect.is_some() && image.rect != rect {
            image.rect = rect;
        }
    }
    let left = |key: SpellKey| {
        inventory.spell(key).map_or((0.0, 0.0), |spell| {
            let seconds = cooldowns.remaining(spell);
            (seconds, seconds / spell.def().cooldown)
        })
    };
    for (shade, mut node) in &mut shades {
        let height = px((left(shade.0).1 * ICON).ceil());
        if node.height != height {
            node.height = height;
        }
    }
    for (time, mut text) in &mut times {
        let (seconds, _) = left(time.0);
        let value = match seconds {
            0.0 => String::new(),
            s if s < 1.0 => format!("{s:.1}").replace('.', ","),
            s => format!("{:.0}", s.ceil()),
        };
        set_text(&mut text, value);
    }
}

fn update_dragon(
    state: Res<DragonState>,
    fighting: Query<(), (With<Dragon>, Without<Shielded>, Without<Dead>)>,
    player: Single<&Position, With<LocalPlayer>>,
    mut bar: Single<&mut Visibility, With<DragonBar>>,
    mut text: Single<&mut Text, With<DragonReturn>>,
) {
    // The points of the battle are shown in the same place.
    let is_above = is_in_the_sky(player.0);
    bar.set_if_neq(shown(!fighting.is_empty() && !is_above));
    let value = match state.phase {
        DragonPhase::Alive | DragonPhase::Dying => String::new(),
        _ if is_above => String::new(),
        DragonPhase::Gone | DragonPhase::Warning => {
            let left = (DRAGON_RESPAWN - state.since_death).max(0.0).ceil();
            format!("La cassa è aperta. Il drago torna tra {left:.0} s")
        }
    };
    set_text(&mut text, value);
}

fn update_zone(
    map: Res<Map>,
    player: Single<&Position, With<LocalPlayer>>,
    mut text: Single<&mut Text, With<ZoneName>>,
    mut hint: Single<&mut Node, With<ZoneHint>>,
) {
    let is_arrived = map.arena.contains(player.0);
    let is_above = is_in_the_sky(player.0);
    let display = if is_arrived || is_above {
        Display::None
    } else {
        Display::Flex
    };
    if hint.display != display {
        hint.display = display;
    }
    let name = if is_arrived {
        "Tana di Vharok"
    } else if is_above {
        "Isola dei Venti"
    } else {
        map.tile_at(player.0).map_or("", |tile| tile.zone().name())
    };
    set_text(&mut text, name.to_owned());
}

fn update_notice(
    time: Res<Time>,
    mut notices: MessageReader<Notice>,
    notice: Single<(&mut NoticeText, &mut Text)>,
) {
    let (mut notice, mut text) = notice.into_inner();
    if let Some(Notice(value)) = notices.read().last() {
        notice.0 = NOTICE_TIME;
        set_text(&mut text, (*value).to_owned());
    } else if notice.0 > 0.0 {
        notice.0 -= time.delta_secs();
        if notice.0 <= 0.0 {
            set_text(&mut text, String::new());
        }
    }
}

fn update_death(
    player: Single<Option<&Respawning>, With<LocalPlayer>>,
    mut screen: Single<&mut Visibility, With<DeathScreen>>,
    mut text: Single<&mut Text, With<DeathTime>>,
) {
    screen.set_if_neq(shown(player.is_some()));
    if let Some(waiting) = *player {
        let left = waiting.0.max(0.0).ceil();
        set_text(&mut text, format!("Ti risvegli tra {left:.0}"));
    }
}
