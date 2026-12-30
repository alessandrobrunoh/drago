//! Who is playing, shown while TAB is held down: the results of both teams
//! during a battle, everybody online otherwise.

use bevy::prelude::*;

use super::{
    GOLD, MUTED, SLOT, TEXT,
    battle::team_text,
    chat,
    guild::{GuildWindow, invite_in_guild},
    inventory::VaultWindow,
    label,
    market::MarketWindow,
    panel, text_button,
};
use crate::{
    actors::Player,
    battle::{Battle, Phase, Standing, Standings, Team},
    guilds::{GuildCommand, OwnGuild, Permission},
    keys::Action,
    net::Online,
    online::LocalPlayer,
    render::{DrawSet, atlas::Atlas},
    settings::Settings,
    social::{Companions, Party, Roster, SocialCommand},
    state::AppState,
};

/// Names shown when nobody is fighting.
const MOST_NAMES: usize = 40;
const COLUMNS: u16 = 4;
/// Title and width of the columns of a battle.
const FIELDS: [(&str, f32); 6] = [
    ("", 190.0),
    ("Uccisioni", 86.0),
    ("Morti", 62.0),
    ("Danni", 74.0),
    ("Cure", 74.0),
    ("Torri", 58.0),
];

#[derive(Component)]
struct Scoreboard;

pub struct ScoreboardPlugin;

impl Plugin for ScoreboardPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            rebuild
                .after(DrawSet::Input)
                .run_if(in_state(AppState::Playing))
                .run_if(resource_exists::<Online>),
        )
        .add_systems(OnExit(AppState::Playing), forget);
    }
}

fn forget(
    mut roster: ResMut<Roster>,
    mut standings: ResMut<Standings>,
    mut battle: ResMut<Battle>,
) {
    roster.0.clear();
    standings.0.clear();
    *battle = Battle::default();
}

fn rebuild(
    mut commands: Commands,
    atlas: Res<Atlas>,
    (keys, settings): (Res<ButtonInput<KeyCode>>, Res<Settings>),
    (chat, market, vault, guild, friends, splitting): (
        Res<chat::Chat>,
        Res<MarketWindow>,
        Res<VaultWindow>,
        Res<GuildWindow>,
        Res<super::friends::Open>,
        Res<super::inventory::Splitting>,
    ),
    own_guild: Res<OwnGuild>,
    battle: Res<Battle>,
    standings: Res<Standings>,
    roster: Res<Roster>,
    companions: Res<Companions>,
    player: Single<(&Player, Has<Team>, Has<Party>), With<LocalPlayer>>,
    drawn: Query<Entity, With<Scoreboard>>,
    mut last: Local<(bool, bool)>,
) {
    let (me, is_fighting, has_party) = *player;
    let is_over = is_fighting && matches!(battle.phase, Phase::Over(_));
    let is_held = keys.pressed(settings.keys.of(Action::People))
        && chat::is_not_writing(chat, market, vault, guild, friends, splitting);
    let state = (is_held || is_over, is_fighting);
    let is_stale = if is_fighting {
        standings.is_changed()
    } else {
        roster.is_changed() || own_guild.is_changed()
    };
    if *last == state && !(is_stale && state.0) {
        return;
    }
    *last = state;
    for entity in &drawn {
        commands.entity(entity).despawn();
    }
    if !state.0 {
        return;
    }
    commands
        .spawn((
            Scoreboard,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                padding: px(120).top(),
                ..default()
            },
            GlobalZIndex(4),
            Pickable::IGNORE,
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|screen| {
            if is_fighting {
                spawn_results(screen, &atlas, &standings.0, &me.name);
            } else {
                let friends = companions.0.iter().map(|friend| friend.name.as_str());
                let friends: Vec<&str> = friends.filter(|_| has_party).collect();
                // Who may invite in the guild, and those who are in already.
                let members = own_guild
                    .view
                    .as_ref()
                    .filter(|view| view.has(Permission::Invite))
                    .map(|view| view.members.iter().map(|it| it.name.as_str()).collect());
                spawn_names(screen, &atlas, &roster.0, &me.name, &friends, members);
            }
        });
}

fn spawn_results(
    screen: &mut ChildSpawnerCommands,
    atlas: &Atlas,
    standings: &[Standing],
    own_name: &str,
) {
    screen
        .spawn((
            Node {
                column_gap: px(14),
                align_items: AlignItems::FlexStart,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|teams| {
            for team in Team::ALL {
                teams
                    .spawn(panel(Node {
                        padding: px(10).all(),
                        row_gap: px(2),
                        ..default()
                    }))
                    .with_children(|table| {
                        let titles = FIELDS.map(|(title, _)| title.to_owned());
                        let mut titles = titles;
                        titles[0] = team.name().to_owned();
                        let color = team_text(team);
                        spawn_row(table, atlas, &titles, 18.0, color, MUTED);
                        for line in standings.iter().filter(|line| line.team == team) {
                            let score = line.score;
                            let color = if line.name == own_name { GOLD } else { TEXT };
                            let values = [
                                line.name.clone(),
                                score.kills.to_string(),
                                score.deaths.to_string(),
                                format!("{:.0}", score.damage),
                                format!("{:.0}", score.healing),
                                score.towers.to_string(),
                            ];
                            spawn_row(table, atlas, &values, 21.0, color, color);
                        }
                    });
            }
        });
}

fn spawn_row(
    table: &mut ChildSpawnerCommands,
    atlas: &Atlas,
    values: &[String; 6],
    size: f32,
    first: Color,
    others: Color,
) {
    table
        .spawn((Node::default(), Pickable::IGNORE))
        .with_children(|row| {
            for (index, (value, (_, width))) in values.iter().zip(FIELDS).enumerate() {
                let (side, color) = if index == 0 {
                    (JustifyContent::FlexStart, first)
                } else {
                    (JustifyContent::FlexEnd, others)
                };
                row.spawn((
                    Node {
                        width: px(width),
                        justify_content: side,
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_child(label(atlas, value.clone(), size, color));
            }
        });
}

fn spawn_names(
    screen: &mut ChildSpawnerCommands,
    atlas: &Atlas,
    names: &[String],
    own_name: &str,
    friends: &[&str],
    members: Option<Vec<&str>>,
) {
    screen.spawn(panel(Node::default())).with_children(|panel| {
        let title = match names.len() {
            1 => "Una persona sta giocando".to_owned(),
            count => format!("{count} persone stanno giocando"),
        };
        panel.spawn(super::style::heading(atlas, title));
        panel
            .spawn((
                Node {
                    display: Display::Grid,
                    // Two buttons beside a name need more room.
                    grid_template_columns: RepeatedGridTrack::px(
                        COLUMNS,
                        if members.is_some() { 300.0 } else { 236.0 },
                    ),
                    column_gap: px(12),
                    row_gap: px(4),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|grid| {
                for name in names.iter().take(MOST_NAMES) {
                    let may_ask = members
                        .as_ref()
                        .is_some_and(|members| !members.contains(&name.as_str()));
                    spawn_name(grid, atlas, name, own_name, friends, may_ask);
                }
            });
        let hidden = names.len().saturating_sub(MOST_NAMES);
        if hidden > 0 {
            panel.spawn(label(atlas, format!("e altri {hidden}"), 18.0, MUTED));
        }
    });
}

fn spawn_name(
    grid: &mut ChildSpawnerCommands,
    atlas: &Atlas,
    name: &str,
    own_name: &str,
    friends: &[&str],
    may_ask_in_guild: bool,
) {
    let is_known = name == own_name || friends.contains(&name);
    grid.spawn((
        Node {
            height: px(34),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_children(|cell| {
        let color = if name == own_name {
            GOLD
        } else if is_known {
            super::GREEN.lighter(0.15)
        } else {
            TEXT
        };
        cell.spawn(label(atlas, name, 20.0, color));
        cell.spawn((
            Node {
                column_gap: px(4),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|buttons| {
            if !is_known {
                let name = name.to_owned();
                text_button(buttons, atlas, "Invita", SLOT).observe(
                    move |_: On<PointerClick>, mut commands: MessageWriter<SocialCommand>| {
                        commands.write(SocialCommand::Invite { name: name.clone() });
                    },
                );
            }
            if may_ask_in_guild && name != own_name {
                invite_in_guild(buttons, atlas).observe(invite_by(name.to_owned()));
            }
        });
    });
}

fn invite_by(name: String) -> impl Fn(On<PointerClick>, MessageWriter<GuildCommand>) {
    move |_, mut commands| {
        commands.write(GuildCommand::Invite { name: name.clone() });
    }
}
