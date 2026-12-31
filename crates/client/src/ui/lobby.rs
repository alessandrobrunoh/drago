//! The room before a battle, over everything else: who is there, in which team,
//! and who is ready. While it is open only its texts change, so that a click is
//! never lost because somebody else did something.

use bevy::prelude::*;

use super::{
    GOLD, GREEN, INK, MUTED, Paint, RED, SLOT, TEXT,
    battle::{team_color, team_text},
    button, button_frame, label, panel, set_text,
    style::INNER,
};
use crate::{
    actors::Player,
    battle::{Battle, Lobby, Phase, Queued, Seat, Team},
    config::TEAM_SIZE,
    online::LocalPlayer,
    render::atlas::Atlas,
    social::SocialCommand,
    state::AppState,
};

const TEAM_WIDTH: f32 = 380.0;
const ROW_HEIGHT: f32 = 27.0;

#[derive(Component)]
struct Room;
#[derive(Component)]
struct News;
#[derive(Component)]
struct TeamTitle(Team);
#[derive(Component)]
struct TeamButton(Team);
#[derive(Component)]
struct TeamButtonText(Team);
/// Name of the person in one of the places of a team.
#[derive(Component)]
struct SeatName(Team, usize);
#[derive(Component)]
struct SeatState(Team, usize);
#[derive(Component)]
struct ReadyButton;
#[derive(Component)]
struct ReadyText;

pub struct LobbyPlugin;

impl Plugin for LobbyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                open_or_close,
                (
                    update_news,
                    update_teams,
                    update_names,
                    update_states,
                    update_ready,
                )
                    .run_if(is_waiting),
            )
                .chain()
                .run_if(in_state(AppState::Playing)),
        );
    }
}

/// Condition of what must not happen under the room, or only in it.
pub fn is_waiting(player: Query<(), (With<LocalPlayer>, With<Queued>)>) -> bool {
    !player.is_empty()
}

fn open_or_close(
    mut commands: Commands,
    atlas: Res<Atlas>,
    waiting: Query<(), (With<LocalPlayer>, With<Queued>)>,
    room: Query<Entity, With<Room>>,
) {
    if waiting.is_empty() {
        for entity in &room {
            commands.entity(entity).despawn();
        }
    } else if room.is_empty() {
        spawn(&mut commands, &atlas);
    }
}

fn spawn(commands: &mut Commands, atlas: &Atlas) {
    commands
        .spawn((
            Room,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(INK.with_alpha(0.94)),
            // Below the settings only.
            GlobalZIndex(15),
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|screen| {
            screen
                .spawn(panel(Node {
                    align_items: AlignItems::Center,
                    ..default()
                }))
                .with_children(|room| {
                    room.spawn(super::style::heading(atlas, "Arena: cattura i punti"));
                    room.spawn((News, label(atlas, "", 26.0, TEXT)));
                    room.spawn((
                        Node {
                            column_gap: px(14),
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .with_children(|teams| {
                        for team in Team::ALL {
                            spawn_team(teams, atlas, team);
                        }
                    });
                    spawn_controls(room, atlas);
                });
        });
}

fn spawn_team(teams: &mut ChildSpawnerCommands, atlas: &Atlas, team: Team) {
    teams
        .spawn(panel(Node {
            width: px(TEAM_WIDTH),
            row_gap: px(0),
            ..default()
        }))
        .with_children(|table| {
            table
                .spawn((spread(40.0), Pickable::IGNORE))
                .with_children(|header| {
                    header.spawn((TeamTitle(team), label(atlas, "", 26.0, team_text(team))));
                    let mut entity = header.spawn((TeamButton(team), button_frame(SLOT)));
                    button(&mut entity, SLOT);
                    entity
                        .with_child((TeamButtonText(team), label(atlas, "", 21.0, TEXT)))
                        .observe(
                            move |_: On<PointerClick>,
                                  mut commands: MessageWriter<SocialCommand>| {
                                commands.write(SocialCommand::ChooseTeam(team));
                            },
                        );
                });
            for place in 0..TEAM_SIZE {
                table
                    .spawn((
                        Node {
                            border_radius: INNER,
                            padding: px(8).horizontal(),
                            ..spread(ROW_HEIGHT)
                        },
                        BackgroundColor(INK.with_alpha(if place % 2 == 0 { 0.42 } else { 0.0 })),
                        Pickable::IGNORE,
                    ))
                    .with_children(|row| {
                        row.spawn((SeatName(team, place), label(atlas, "", 21.0, TEXT)));
                        row.spawn((SeatState(team, place), label(atlas, "", 21.0, MUTED)));
                    });
            }
        });
}

/// A line with something at both ends.
fn spread(height: f32) -> Node {
    Node {
        height: px(height),
        justify_content: JustifyContent::SpaceBetween,
        align_items: AlignItems::Center,
        ..default()
    }
}

fn spawn_controls(room: &mut ChildSpawnerCommands, atlas: &Atlas) {
    room.spawn((
        Node {
            column_gap: px(14),
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_children(|row| {
        let mut ready = row.spawn((ReadyButton, button_frame(GREEN)));
        button(&mut ready, GREEN);
        ready
            .with_child((ReadyText, label(atlas, "", 26.0, TEXT)))
            .observe(
                |_: On<PointerClick>,
                 own: Single<&Queued, With<LocalPlayer>>,
                 mut commands: MessageWriter<SocialCommand>| {
                    let is_ready = !own.is_ready;
                    commands.write(SocialCommand::GetReady { is_ready });
                },
            );
        let mut way_out = row.spawn(button_frame(RED));
        button(&mut way_out, RED);
        way_out
            .with_child(label(atlas, "Esci dalla coda", 21.0, TEXT))
            .observe(
                |_: On<PointerClick>, mut commands: MessageWriter<SocialCommand>| {
                    commands.write(SocialCommand::LeaveBattle);
                },
            );
    });
}

fn update_news(
    battle: Res<Battle>,
    lobby: Res<Lobby>,
    news: Single<(&mut Text, &mut TextColor), With<News>>,
) {
    let people = lobby.0.len();
    let ready = lobby.0.iter().filter(|seat| seat.is_ready).count();
    let (text, color) = match battle.phase {
        Phase::Starting => (
            format!("Tutti pronti: si parte tra {:.0}", battle.clock.ceil()),
            GOLD,
        ),
        Phase::Fighting => {
            let left = battle.clock.ceil() as u32;
            let (minutes, seconds) = (left / 60, left % 60);
            (
                format!("Partita in corso: finisce al massimo tra {minutes}:{seconds:02}"),
                MUTED,
            )
        }
        Phase::Over(_) => ("La partita in corso sta finendo".to_owned(), MUTED),
        Phase::Empty if Team::ALL.iter().any(|team| lobby.count(*team) == 0) => {
            ("Serve almeno una persona in ogni squadra".to_owned(), TEXT)
        }
        Phase::Empty => (
            format!("Pronti {ready} su {people}: si parte quando lo sono tutti"),
            TEXT,
        ),
    };
    let (mut shown_text, mut shown_color) = news.into_inner();
    set_text(&mut shown_text, text);
    shown_color.set_if_neq(TextColor(color));
}

fn update_teams(
    lobby: Res<Lobby>,
    own: Single<&Queued, With<LocalPlayer>>,
    mut titles: Query<(&TeamTitle, &mut Text), Without<TeamButtonText>>,
    mut texts: Query<(&TeamButtonText, &mut Text)>,
    mut buttons: Query<(&TeamButton, &mut Paint, &mut BackgroundColor)>,
) {
    for (title, mut text) in &mut titles {
        let count = lobby.count(title.0);
        set_text(&mut text, format!("{} {count}/{TEAM_SIZE}", title.0.name()));
    }
    for (side, mut text) in &mut texts {
        let word = if own.team == side.0 {
            "La tua squadra"
        } else if lobby.count(side.0) >= TEAM_SIZE {
            "Completa"
        } else {
            "Entra qui"
        };
        set_text(&mut text, word.to_owned());
    }
    for (side, paint, shown_color) in &mut buttons {
        let color = if own.team == side.0 {
            team_color(side.0)
        } else {
            SLOT
        };
        repaint(paint, shown_color, color);
    }
}

/// Only when it changes: the mouse over the button lights it up.
fn repaint(mut paint: Mut<Paint>, mut shown_color: Mut<BackgroundColor>, color: Color) {
    if paint.0 != color {
        paint.0 = color;
        shown_color.0 = color;
    }
}

fn seat(lobby: &Lobby, team: Team, place: usize) -> Option<&Seat> {
    lobby.0.iter().filter(|seat| seat.team == team).nth(place)
}

fn update_names(
    lobby: Res<Lobby>,
    me: Single<&Player, With<LocalPlayer>>,
    mut names: Query<(&SeatName, &mut Text, &mut TextColor)>,
) {
    for (place, mut text, mut color) in &mut names {
        let (name, shade) = match seat(&lobby, place.0, place.1) {
            Some(seat) if seat.name == me.name => (seat.name.as_str(), GOLD),
            Some(seat) => (seat.name.as_str(), TEXT),
            None => ("-", SLOT),
        };
        set_text(&mut text, name.to_owned());
        color.set_if_neq(TextColor(shade));
    }
}

fn update_states(lobby: Res<Lobby>, mut states: Query<(&SeatState, &mut Text, &mut TextColor)>) {
    for (place, mut text, mut color) in &mut states {
        let (word, shade) = match seat(&lobby, place.0, place.1) {
            Some(seat) if seat.is_ready => ("Pronto", GREEN.lighter(0.15)),
            Some(_) => ("In attesa", MUTED),
            None => ("", MUTED),
        };
        set_text(&mut text, word.to_owned());
        color.set_if_neq(TextColor(shade));
    }
}

fn update_ready(
    own: Single<&Queued, With<LocalPlayer>>,
    ready: Single<(&mut Paint, &mut BackgroundColor), With<ReadyButton>>,
    mut text: Single<&mut Text, With<ReadyText>>,
) {
    let (word, color) = if own.is_ready {
        ("Non sono pronto", SLOT)
    } else {
        ("Sono pronto", GREEN)
    };
    set_text(&mut text, word.to_owned());
    let (paint, shown_color) = ready.into_inner();
    repaint(paint, shown_color, color);
}
