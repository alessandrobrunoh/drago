//! Entering a battle, its points and towers, and how it ended.

use bevy::prelude::*;

use super::{
    EDGE, GOLD, INK, MUTED, Paint, RED, SLOT, TEXT, button, button_frame, label, set_text, shown,
    statuses::TopCentre,
};
use crate::{
    actors::Position,
    battle::{Battle, Phase, Team},
    config::TOWER_RADIUS,
    mounts::Riding,
    net::Online,
    online::LocalPlayer,
    render::atlas::Atlas,
    social::SocialCommand,
    state::AppState,
    world::island::ISLAND,
};

const TOWER_NAMES: [&str; 3] = ["A", "B", "C"];
const TOWER_WIDTH: f32 = 54.0;

pub fn team_color(team: Team) -> Color {
    match team {
        Team::Blue => Color::srgb_u8(48, 136, 255),
        Team::Red => Color::srgb_u8(240, 58, 86),
    }
}

/// Light ink for dark panels, separate from the saturated arena markers.
pub(super) fn team_text(team: Team) -> Color {
    match team {
        Team::Blue => Color::srgb_u8(144, 204, 255),
        Team::Red => Color::srgb_u8(255, 151, 139),
    }
}

#[derive(Component)]
struct EntryButton;
#[derive(Component)]
struct EntryText;
#[derive(Component)]
struct EntryHint;
#[derive(Component)]
struct BattleBar;
#[derive(Component)]
struct Points(Team);
#[derive(Component)]
struct Clock;
#[derive(Component)]
struct TowerBox(usize);
#[derive(Component)]
struct TowerFill(usize);
#[derive(Component)]
struct TowerText(usize);
/// For who rides inside the circle of a tower.
#[derive(Component)]
struct TowerHint;
#[derive(Component)]
struct ResultText;
#[derive(Component)]
struct ResultHint;

pub struct BattleInterfacePlugin;

impl Plugin for BattleInterfacePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(AppState::Playing),
            spawn.run_if(resource_exists::<Online>),
        )
        .add_systems(
            Update,
            (
                update_entry,
                update_bar,
                update_towers,
                update_tower_hint,
                update_result,
            )
                .run_if(in_state(AppState::Playing))
                .run_if(resource_exists::<Online>),
        );
    }
}

fn centered(top: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        top: px(top),
        width: percent(100),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(4),
        ..default()
    }
}

fn spawn(mut commands: Commands, atlas: Res<Atlas>) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px(14),
                right: px(14),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexEnd,
                row_gap: px(4),
                ..default()
            },
            Pickable::IGNORE,
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|corner| {
            corner
                .spawn((
                    Node {
                        column_gap: px(8),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|row| {
                    super::mail::entry(row, &atlas);
                    let mut entry = row.spawn((EntryButton, button_frame(RED)));
                    button(&mut entry, RED);
                    entry
                        .with_child((EntryText, label(&atlas, "", 26.0, TEXT)))
                        .observe(ask);
                });
            corner.spawn((EntryHint, label(&atlas, "", 18.0, TEXT)));
        });
    commands
        .spawn((
            BattleBar,
            centered(14.0),
            Visibility::Hidden,
            Pickable::IGNORE,
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|bar| {
            spawn_points(bar, &atlas);
            spawn_towers(bar, &atlas);
            bar.spawn((TowerHint, label(&atlas, "", 21.0, GOLD)));
        });
    commands
        .spawn((
            centered(170.0),
            Pickable::IGNORE,
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|middle| {
            middle.spawn((ResultText, label(&atlas, "", 34.0, GOLD)));
            middle.spawn((ResultHint, label(&atlas, "", 21.0, TEXT)));
        });
}

fn ask(
    _: On<PointerClick>,
    player: Single<Has<Team>, With<LocalPlayer>>,
    mut commands: MessageWriter<SocialCommand>,
) {
    let is_fighting = *player;
    commands.write(if is_fighting {
        SocialCommand::LeaveBattle
    } else {
        SocialCommand::JoinBattle
    });
}

fn spawn_points(bar: &mut ChildSpawnerCommands, atlas: &Atlas) {
    bar.spawn((
        TopCentre,
        Node {
            align_items: AlignItems::Center,
            column_gap: px(16),
            padding: UiRect::axes(px(16), px(5)),
            ..default()
        },
        BackgroundColor(INK.with_alpha(0.94)),
        super::style::Surface::Trim,
        Pickable::IGNORE,
    ))
    .with_children(|row| {
        let side = |team: Team| {
            (
                Node {
                    // Wider, the bar would touch the badge of who is selected.
                    width: px(124),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                Pickable::IGNORE,
                children![(Points(team), label(atlas, "", 26.0, team_text(team)))],
            )
        };
        row.spawn(side(Team::Blue));
        row.spawn((Clock, label(atlas, "", 26.0, TEXT)));
        row.spawn(side(Team::Red));
    });
}

fn spawn_towers(bar: &mut ChildSpawnerCommands, atlas: &Atlas) {
    bar.spawn((
        Node {
            column_gap: px(10),
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_children(|row| {
        for index in 0..TOWER_NAMES.len() {
            row.spawn((
                TowerBox(index),
                Node {
                    width: px(TOWER_WIDTH),
                    height: px(32),
                    border: px(3).all(),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(INK.with_alpha(0.85)),
                BorderColor::all(EDGE),
                Pickable::IGNORE,
            ))
            .with_children(|tower| {
                tower.spawn((
                    TowerFill(index),
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(0),
                        top: px(0),
                        width: percent(0),
                        height: percent(100),
                        border_radius: super::style::INNER,
                        ..default()
                    },
                    BackgroundColor(SLOT),
                    Pickable::IGNORE,
                ));
                tower.spawn((TowerText(index), label(atlas, "", 22.0, TEXT)));
            });
        }
    });
}

fn update_entry(
    battle: Res<Battle>,
    player: Single<Has<Team>, With<LocalPlayer>>,
    entry: Single<(&mut Paint, &mut BackgroundColor), With<EntryButton>>,
    mut text: Single<&mut Text, (With<EntryText>, Without<EntryHint>)>,
    mut hint: Single<&mut Text, With<EntryHint>>,
) {
    let is_fighting = *player;
    let (action, color) = if is_fighting {
        ("Abbandona", SLOT)
    } else {
        ("Arena", RED)
    };
    set_text(&mut text, action.to_owned());
    let (mut paint, mut shown_color) = entry.into_inner();
    // Only when it changes: the mouse over the button lights it up.
    if paint.0 != color {
        paint.0 = color;
        shown_color.0 = color;
    }
    let people = match battle.queued {
        1 => "1 persona in coda".to_owned(),
        count => format!("{count} persone in coda"),
    };
    let news = match battle.phase {
        _ if is_fighting => String::new(),
        Phase::Starting => format!("Si parte tra {:.0} s ({people})", battle.clock.ceil()),
        Phase::Fighting | Phase::Over(_) => format!("Partita in corso ({people})"),
        Phase::Empty if battle.queued > 0 => people,
        Phase::Empty => String::new(),
    };
    set_text(&mut hint, news);
}

fn update_bar(
    battle: Res<Battle>,
    team: Single<Option<&Team>, With<LocalPlayer>>,
    mut bar: Single<&mut Visibility, With<BattleBar>>,
    mut points: Query<(&Points, &mut Text), Without<Clock>>,
    mut clock: Single<&mut Text, With<Clock>>,
) {
    bar.set_if_neq(shown(team.is_some()));
    for (side, mut text) in &mut points {
        let own = if *team == Some(&side.0) {
            "Noi"
        } else {
            "Loro"
        };
        let value = battle.points[side.0 as usize];
        set_text(&mut text, format!("{own}  {value}"));
    }
    let left = match battle.phase {
        Phase::Fighting => battle.clock.ceil() as u32,
        _ => 0,
    };
    set_text(&mut clock, format!("{}:{:02}", left / 60, left % 60));
}

fn update_towers(
    battle: Res<Battle>,
    mut boxes: Query<(&TowerBox, &mut BorderColor)>,
    mut fills: Query<(&TowerFill, &mut Node, &mut BackgroundColor)>,
    mut texts: Query<(&TowerText, &mut Text)>,
) {
    let holder = |hold: f32| if hold > 0.0 { Team::Blue } else { Team::Red };
    for (tower, mut border) in &mut boxes {
        let tower = battle.towers[tower.0];
        let color = match tower.owner {
            _ if tower.is_contested => GOLD,
            Some(team) => team_color(team),
            None => EDGE,
        };
        border.set_if_neq(BorderColor::all(color));
    }
    for (fill, mut node, mut color) in &mut fills {
        let hold = battle.towers[fill.0].hold;
        let width = percent((hold.abs() * 100.0).round());
        if node.width != width {
            node.width = width;
        }
        color.set_if_neq(BackgroundColor(team_color(holder(hold)).darker(0.18)));
    }
    for (tower, mut text) in &mut texts {
        let mark = if battle.towers[tower.0].is_contested {
            "!"
        } else {
            ""
        };
        set_text(&mut text, format!("{}{mark}", TOWER_NAMES[tower.0]));
    }
}

fn update_tower_hint(
    player: Single<(&Position, Has<Riding>), With<LocalPlayer>>,
    mut hint: Single<&mut Text, With<TowerHint>>,
) {
    let (position, is_riding) = *player;
    let is_near = |tower: &Vec2| position.0.distance(*tower) <= TOWER_RADIUS;
    let is_useless = is_riding && ISLAND.towers.iter().any(is_near);
    let text = if is_useless {
        "Smonta per conquistare la torre"
    } else {
        ""
    };
    set_text(&mut hint, text.to_owned());
}

fn update_result(
    battle: Res<Battle>,
    team: Single<Option<&Team>, With<LocalPlayer>>,
    mut result: Single<(&mut Text, &mut TextColor), With<ResultText>>,
    mut hint: Single<&mut Text, (With<ResultHint>, Without<ResultText>)>,
) {
    let (text, color) = match (battle.phase, *team) {
        (Phase::Over(None), Some(_)) => ("Pareggio", TEXT),
        (Phase::Over(Some(winner)), Some(own)) if winner == *own => ("Vittoria", GOLD),
        (Phase::Over(Some(_)), Some(_)) => ("Sconfitta", MUTED),
        _ => ("", TEXT),
    };
    set_text(&mut result.0, text.to_owned());
    result.1.set_if_neq(TextColor(color));
    let news = if text.is_empty() {
        String::new()
    } else {
        format!("Ritorno nel mondo tra {:.0} s", battle.clock.ceil())
    };
    set_text(&mut hint, news);
}
