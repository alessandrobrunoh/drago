//! The words over the battle: who is left and what the callers do, the line of
//! each engage and, at the end, how it went.

use bevy::prelude::*;
use drago_clash::{
    Clash,
    army::Army,
    caller,
    tally::{DEFENCES, Engage, RESULT, Stat, Tally},
};
use drago_client::{
    battle::Team,
    render::{DrawSet, atlas::Atlas},
    state::AppState,
    ui::{EDGE, GOLD, MUTED, PANEL, SLOT, TEXT, label},
};

use crate::{marks::color, watch::Watching};

/// Seconds that the line of an engage and that of its result stay.
const CALL: f32 = 3.5;

/// The interface of the example: the only one left to who watches.
#[derive(Component)]
pub struct Overlay;

/// Each text that changes.
#[derive(Component, Clone, Copy, PartialEq)]
enum Words {
    Title,
    Alive(Team),
    Caller(Team),
    Defences(Team),
    Engages,
    Call,
    Outcome,
    End,
    Keys,
}

#[derive(Component)]
struct LifeBar(Team);

/// The box of the two armies, and the line of the keys: they leave their places
/// to the bars of the game for who plays.
#[derive(Component)]
struct Corner;

#[derive(Component)]
struct KeyLine;

pub struct PanelPlugin;

impl Plugin for PanelPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Playing), build)
            .add_systems(Update, (place, write).in_set(DrawSet::Effects));
    }
}

fn boxed() -> impl Bundle {
    (
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(6),
            padding: UiRect::all(px(12)),
            border: UiRect::all(px(3)),
            ..default()
        },
        BackgroundColor(PANEL.with_alpha(0.92)),
        BorderColor::all(EDGE),
    )
}

fn line(atlas: &Atlas, words: Words, size: f32, color: Color) -> impl Bundle {
    (words, label(atlas, "", size, color))
}

/// A strip across the screen with what it holds in its middle.
fn strip(top: Val, bottom: Val) -> impl Bundle {
    (
        Overlay,
        Node {
            position_type: PositionType::Absolute,
            top,
            bottom,
            width: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(6),
            ..default()
        },
        Pickable::IGNORE,
        DespawnOnExit(AppState::Playing),
    )
}

fn build(mut commands: Commands, atlas: Res<Atlas>) {
    let atlas = &*atlas;
    commands
        .spawn((
            Overlay,
            Corner,
            Node {
                position_type: PositionType::Absolute,
                left: px(12),
                top: px(12),
                width: px(400),
                ..default()
            },
            Pickable::IGNORE,
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|root| {
            root.spawn(boxed())
                .insert(Node {
                    width: percent(100),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(6),
                    padding: UiRect::all(px(12)),
                    border: UiRect::all(px(3)),
                    ..default()
                })
                .with_children(|panel| {
                    panel.spawn(line(atlas, Words::Title, 22.0, GOLD));
                    for side in Team::ALL {
                        panel.spawn(line(atlas, Words::Alive(side), 22.0, color(side)));
                        panel
                            .spawn((
                                Node {
                                    width: percent(100),
                                    height: px(10),
                                    ..default()
                                },
                                BackgroundColor(SLOT),
                            ))
                            .with_child((
                                LifeBar(side),
                                Node {
                                    width: percent(100),
                                    height: percent(100),
                                    ..default()
                                },
                                BackgroundColor(color(side)),
                            ));
                        panel.spawn(line(atlas, Words::Caller(side), 18.0, TEXT));
                        panel.spawn(line(atlas, Words::Defences(side), 16.0, MUTED));
                    }
                    panel.spawn(line(atlas, Words::Engages, 18.0, MUTED));
                });
        });

    commands
        .spawn(strip(px(64), Val::Auto))
        .with_children(|top| {
            for (words, size) in [(Words::Call, 36.0), (Words::Outcome, 26.0)] {
                top.spawn(boxed())
                    .with_child(line(atlas, words, size, TEXT));
            }
        });
    commands
        .spawn(strip(percent(30), Val::Auto))
        .with_children(|middle| {
            middle
                .spawn(boxed())
                .with_child(line(atlas, Words::End, 24.0, TEXT));
        });
    commands
        .spawn((strip(Val::Auto, px(8)), KeyLine))
        .with_children(|bottom| {
            bottom
                .spawn(boxed())
                .with_child(line(atlas, Words::Keys, 16.0, MUTED));
        });
}

fn place(
    watching: Res<Watching>,
    mut corner: Single<&mut Node, (With<Corner>, Without<KeyLine>)>,
    mut keys: Single<&mut Node, (With<KeyLine>, Without<Corner>)>,
) {
    let (left, right) = if watching.plays {
        (Val::Auto, px(12))
    } else {
        (px(12), Val::Auto)
    };
    if corner.left != left {
        (corner.left, corner.right) = (left, right);
    }
    let (top, bottom) = if watching.plays {
        (px(12), Val::Auto)
    } else {
        (Val::Auto, px(8))
    };
    if keys.top != top {
        (keys.top, keys.bottom) = (top, bottom);
    }
}

fn plural(side: Team) -> &'static str {
    match side {
        Team::Blue => "AZZURRI",
        Team::Red => "ROSSI",
    }
}

/// How a fighter is called: they have no name.
fn who(army: &Army, at: usize) -> String {
    let mind = &army.minds[at];
    let side = match mind.side {
        Team::Blue => "Azzurro",
        Team::Red => "Rosso",
    };
    format!(
        "{} {side}, gruppo {}",
        mind.role().name(),
        mind.party.div_ceil(2)
    )
}

fn call(engage: &Engage) -> String {
    let mut words = format!("INGAGGIO {}: {} dentro", plural(engage.side), engage.inside);
    if !engage.caught.is_empty() {
        words.push_str(&format!(", {} presi", engage.caught.len()));
    }
    words
}

fn outcome(engage: &Engage) -> String {
    let own = engage.fallen[engage.side as usize];
    let theirs = engage.fallen[engage.side.other() as usize];
    format!(
        "Esito per gli {}: {theirs} caduti a {own}",
        match engage.side {
            Team::Blue => "Azzurri",
            Team::Red => "Rossi",
        }
    )
}

/// Winner, survivors and who did the most of each thing.
fn ending(army: &Army, tally: &Tally, alive: [usize; 2]) -> Option<String> {
    let (winner, at) = tally.over?;
    let title = match winner {
        Some(side) => format!("VINCONO GLI {}", plural(side)),
        None => "PAREGGIO".to_owned(),
    };
    let mut text = format!(
        "{title}\nIn piedi: {} Azzurri, {} Rossi · {} di battaglia · {} ingaggi",
        alive[0],
        alive[1],
        clock_words(at),
        tally.engages.len()
    );
    type Measure = fn(&Stat) -> f32;
    let measures: [(&str, Measure); 4] = [
        ("Uccisioni", |stat| stat.kills as f32),
        ("Danni", |stat| stat.damage),
        ("Cure", |stat| stat.healing),
        ("Scudi", |stat| stat.shielding),
    ];
    for (name, measure) in measures {
        let best = (0..tally.stats.len())
            .max_by(|&a, &b| measure(&tally.stats[a]).total_cmp(&measure(&tally.stats[b])));
        if let Some(best) = best {
            text.push_str(&format!(
                "\n{name}: {:.0} · {}",
                measure(&tally.stats[best]),
                who(army, best)
            ));
        }
    }
    Some(text)
}

/// How often a side used each of the new defences, under their names in the
/// game.
fn defences(tally: &Tally, side: Team) -> String {
    let used: Vec<String> = DEFENCES
        .iter()
        .enumerate()
        .filter_map(|(ability, (spell, _))| {
            let casts = tally
                .defences
                .iter()
                .filter(|defence| defence.ability == ability && defence.side == side)
                .count();
            (casts > 0).then(|| format!("{} {casts}", spell.def().name))
        })
        .collect();
    if used.is_empty() {
        "Difese: ancora nessuna".to_owned()
    } else {
        format!("Difese: {}", used.join(" · "))
    }
}

fn clock_words(seconds: f32) -> String {
    let seconds = seconds as u32;
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

fn write(
    clash: Option<Res<Clash>>,
    army: Res<Army>,
    tally: Res<Tally>,
    watching: Res<Watching>,
    mut texts: Query<(&Words, &mut Text, &ChildOf)>,
    mut bars: Query<(&LifeBar, &mut Node)>,
    mut boxes: Query<&mut Node, (Without<LifeBar>, Without<Corner>, Without<KeyLine>)>,
    mut roots: Query<&mut Visibility, (With<Overlay>, Without<ChildOf>)>,
) {
    let Some(clash) = clash else {
        return;
    };
    let clock = clash.clock;
    let alive = Team::ALL.map(|side| army.living(side).count());
    let shown = if watching.hides_panel {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };
    for mut visibility in &mut roots {
        visibility.set_if_neq(shown);
    }
    for (bar, mut node) in &mut bars {
        node.width = percent(alive[bar.0 as usize] as f32 / clash.size as f32 * 100.0);
    }

    let latest = tally
        .engages
        .iter()
        .rev()
        .find(|engage| clock - engage.started < CALL);
    let settled = tally.engages.iter().rev().find(|engage| {
        let since = clock - engage.started - RESULT;
        (0.0..CALL).contains(&since) && engage.fallen != [0, 0]
    });
    let is_over = tally.over.is_some();

    for (words, mut text, parent) in &mut texts {
        let written = match *words {
            Words::Title => {
                let mut title = format!(
                    "Scontro {0} contro {0} · seme {1} · {2}",
                    clash.size,
                    clash.seed,
                    clock_words(tally.over.map_or(clock, |(_, at)| at))
                );
                if watching.is_paused {
                    title.push_str(" · PAUSA");
                } else if !watching.plays && watching.speed() != 1.0 {
                    title.push_str(&format!(" · {}x", watching.speed()));
                }
                Some(title)
            }
            Words::Alive(side) => Some(format!(
                "{}: {} in piedi",
                plural(side),
                alive[side as usize]
            )),
            Words::Caller(side) => Some(format!("Comando: {}", caller::report(&army, side))),
            Words::Defences(side) => Some(if clash.has_defences {
                defences(&tally, side)
            } else {
                "Senza le nuove difese".to_owned()
            }),
            Words::Engages => Some(format!("Ingaggi: {}", tally.engages.len())),
            Words::Call => latest.filter(|_| !is_over).map(call),
            Words::Outcome => settled.filter(|_| !is_over).map(outcome),
            Words::End => ending(&army, &tally, alive),
            Words::Keys => Some(if watching.plays {
                "Giochi per gli Azzurri · F1 torna a guardare · F5 ricomincia".to_owned()
            } else {
                let slow = if watching.slows { "sì" } else { "no" };
                let play = if clock < clash.lineup {
                    " · G gioca"
                } else {
                    ""
                };
                format!(
                    "1/2/3 20-50-100 · R nuovo seme · Spazio pausa · -/+ velocità · \
                     WASD/rotella visuale · C regia · M rallenta ({slow}) · H pannello{play} · Esc esci"
                )
            }),
        };
        // A box with nothing to say is not there.
        if let Ok(mut frame) = boxes.get_mut(parent.parent()) {
            let display = if written.is_some() {
                Display::Flex
            } else {
                Display::None
            };
            if frame.display != display {
                frame.display = display;
            }
        }
        let written = written.unwrap_or_default();
        if text.0 != written {
            text.0 = written;
        }
    }
}
