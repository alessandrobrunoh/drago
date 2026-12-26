//! The screen that hides the world while a dungeon loads, and the window of the
//! guide of the city, who brings into any of them.

use bevy::prelude::*;

use super::{
    EDGE, GOLD, INK, MUTED, RED, SLOT, TEXT,
    inventory::{self, InventoryWindow},
    label, panel, text_button, window_place,
};
use crate::{
    actors::player::PlayerCommand,
    dungeons::{Arriving, DungeonId, Storey},
    items::crafting::AtCrafter,
    online::LocalPlayer,
    render::{DrawSet, atlas::Atlas},
    state::AppState,
};

const BAR_WIDTH: f32 = 360.0;
const HINT_WIDTH: f32 = 560.0;
const LIST_WIDTH: f32 = 460.0;

#[derive(Component)]
struct Curtain;
#[derive(Component)]
struct CurtainFill;
#[derive(Component)]
struct GuideWindow;

pub struct DungeonInterfacePlugin;

impl Plugin for DungeonInterfacePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                draw_curtain.after(DrawSet::Place),
                draw_guide.after(DrawSet::Input).after(inventory::use_keys),
            )
                .run_if(in_state(AppState::Playing)),
        );
    }
}

fn draw_curtain(
    mut commands: Commands,
    atlas: Res<Atlas>,
    player: Single<Option<&Arriving>, With<LocalPlayer>>,
    drawn: Query<Entity, With<Curtain>>,
    mut fills: Query<&mut Node, With<CurtainFill>>,
) {
    let Some(arriving) = player.filter(|arriving| arriving.is_loading()) else {
        for entity in &drawn {
            commands.entity(entity).despawn();
        }
        return;
    };
    if drawn.is_empty() {
        spawn_curtain(&mut commands, &atlas, arriving.place);
    }
    for mut fill in &mut fills {
        fill.width = percent(arriving.progress() * 100.0);
    }
}

/// Which floor it is, and how many there are.
pub(super) fn floor_text(storey: Storey) -> String {
    let count = storey.slot.dungeon().def().floors.len();
    format!("Piano {} di {count}", storey.level + 1)
}

fn spawn_curtain(commands: &mut Commands, atlas: &Atlas, place: Option<Storey>) {
    let (name, hint) = place.map_or(("Mondo aperto", "Torni da dove sei venuto"), |storey| {
        let def = storey.slot.dungeon().def();
        (def.name, def.hint)
    });
    commands
        .spawn((
            Curtain,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: px(14),
                ..default()
            },
            BackgroundColor(INK),
            // Below the settings only.
            GlobalZIndex(15),
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|screen| {
            screen.spawn(label(atlas, name, 64.0, GOLD));
            if let Some(storey) = place {
                screen.spawn(label(atlas, &floor_text(storey), 34.0, TEXT));
            }
            screen.spawn((
                Node {
                    max_width: px(HINT_WIDTH),
                    ..default()
                },
                label(atlas, hint, 26.0, TEXT),
                TextLayout::justify(Justify::Center),
            ));
            screen
                .spawn((
                    Node {
                        width: px(BAR_WIDTH),
                        height: px(14),
                        border: px(2).all(),
                        ..default()
                    },
                    BackgroundColor(SLOT),
                    BorderColor::all(EDGE),
                ))
                .with_child((
                    CurtainFill,
                    Node {
                        width: percent(0),
                        height: percent(100),
                        ..default()
                    },
                    BackgroundColor(GOLD),
                ));
        });
}

/// Open while the player talks with the guide, as the window of the crafters:
/// see `inventory::use_keys`, which closes both.
fn draw_guide(
    mut commands: Commands,
    atlas: Res<Atlas>,
    bag: Res<InventoryWindow>,
    player: Single<Option<&AtCrafter>, With<LocalPlayer>>,
    drawn: Query<Entity, With<GuideWindow>>,
) {
    let guide = player
        .map(|at| at.0.def())
        .filter(|def| def.opens_dungeons && !bag.is_open);
    let Some(guide) = guide else {
        for entity in &drawn {
            commands.entity(entity).despawn();
        }
        return;
    };
    if !drawn.is_empty() {
        return;
    }
    commands
        .spawn((
            GuideWindow,
            window_place(),
            Pickable::IGNORE,
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|place| {
            place
                .spawn(panel(Node {
                    width: px(LIST_WIDTH),
                    ..default()
                }))
                .with_children(|panel| {
                    panel
                        .spawn((
                            Node {
                                align_items: AlignItems::Center,
                                column_gap: px(14),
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
                                label(&atlas, guide.name, 30.0, GOLD),
                            ));
                            text_button(header, &atlas, "X", SLOT).observe(
                                |_: On<PointerClick>, mut orders: MessageWriter<PlayerCommand>| {
                                    orders.write(PlayerCommand::CloseCrafter);
                                },
                            );
                        });
                    panel.spawn(label(
                        &atlas,
                        "Scegli un piano: se il tuo gruppo è già dentro, ti porto da loro.",
                        20.0,
                        MUTED,
                    ));
                    for dungeon in DungeonId::ALL {
                        spawn_choice(panel, &atlas, dungeon);
                    }
                });
        });
}

fn spawn_choice(parent: &mut ChildSpawnerCommands, atlas: &Atlas, dungeon: DungeonId) {
    let def = dungeon.def();
    parent
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(6),
                padding: px(8).all(),
                border: px(2).all(),
                ..default()
            },
            BackgroundColor(SLOT),
            BorderColor::all(EDGE),
        ))
        .with_children(|choice| {
            choice.spawn(label(atlas, def.name, 24.0, TEXT));
            choice.spawn(label(atlas, def.hint, 18.0, MUTED));
            choice
                .spawn((
                    Node {
                        align_items: AlignItems::Center,
                        column_gap: px(6),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|floors| {
                    floors.spawn(label(atlas, "Piano", 20.0, TEXT));
                    for level in 0..def.floors.len() as u8 {
                        let name = (level + 1).to_string();
                        text_button(floors, atlas, &name, RED).observe(
                            move |click: On<PointerClick>,
                                  mut orders: MessageWriter<PlayerCommand>| {
                                if click.button == PointerButton::Primary {
                                    orders.write(PlayerCommand::Explore(dungeon, level));
                                }
                            },
                        );
                    }
                });
        });
}
