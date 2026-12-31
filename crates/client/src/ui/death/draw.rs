use bevy::prelude::*;

use super::DeathWindow;
use crate::{
    actors::player::{PlayerCommand, Respawning},
    battle::Team,
    combat::{
        damage::Dead,
        effects::Cause,
        knocked_out::KnockedOut,
        recap::{DamageRecap, RecapSpell},
    },
    config::SACK_TIME,
    online::LocalPlayer,
    render::atlas::Atlas,
    state::AppState,
    ui::{
        GOLD, INK, MUTED, RED, SLOT, TEXT, button_frame, label, panel, set_text, style::Surface,
        text_button,
    },
};

const WIDTH: f32 = 560.0;

/// What is on the screen: it is built again only when this changes.
#[derive(Clone, PartialEq)]
pub(super) struct Shown {
    confirming_death: bool,
    is_knocked_out: bool,
    is_small: bool,
    is_in_battle: bool,
    recap: Option<DamageRecap>,
}

#[derive(Component)]
pub(super) struct Root;

/// How long before getting up.
#[derive(Component)]
pub(super) struct Clock;

/// The word on the button to come back.
#[derive(Component)]
pub(super) struct ReturnText;

/// The blows of the spell under the mouse.
#[derive(Component)]
pub(super) struct Detail;

type Fallen = (
    Has<Dead>,
    Has<KnockedOut>,
    Has<Team>,
    Option<&'static DamageRecap>,
);

pub(super) fn draw(
    mut commands: Commands,
    atlas: Res<Atlas>,
    player: Single<Fallen, With<LocalPlayer>>,
    roots: Query<Entity, With<Root>>,
    mut window: ResMut<DeathWindow>,
    mut drawn: Local<Option<Shown>>,
) {
    let (is_dead, is_knocked_out, is_in_battle, recap) = *player;
    if !is_dead {
        window.is_small = false;
    }
    if !is_knocked_out {
        window.confirming_death = false;
    }
    let shown = is_dead.then(|| Shown {
        confirming_death: window.confirming_death,
        is_knocked_out,
        is_small: window.is_small,
        is_in_battle,
        recap: recap.cloned(),
    });
    // Leaving the game takes the window away with everything else.
    if *drawn == shown && (shown.is_none() || !roots.is_empty()) {
        return;
    }
    drawn.clone_from(&shown);
    for root in &roots {
        commands.entity(root).despawn();
    }
    if let Some(shown) = shown {
        spawn(&mut commands, &atlas, &shown);
    }
}

fn spawn(commands: &mut Commands, atlas: &Atlas, shown: &Shown) {
    let shade = if shown.is_small { 0.0 } else { 0.6 };
    commands
        .spawn((
            Root,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: if shown.is_small {
                    JustifyContent::FlexStart
                } else {
                    JustifyContent::Center
                },
                padding: px(90).top(),
                ..default()
            },
            BackgroundColor(Color::srgba(0.12, 0.02, 0.06, shade)),
            GlobalZIndex(1),
            Pickable::IGNORE,
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|screen| {
            screen
                .spawn(panel(Node {
                    width: px(if shown.is_small { 320.0 } else { WIDTH }),
                    align_items: AlignItems::Stretch,
                    ..default()
                }))
                .with_children(|panel| fill(panel, atlas, shown));
        });
}

fn fill(panel: &mut ChildSpawnerCommands, atlas: &Atlas, shown: &Shown) {
    let title = if shown.is_knocked_out {
        "Sei a terra"
    } else {
        "Sei morto"
    };
    panel.spawn((
        Node {
            justify_content: JustifyContent::Center,
            padding: UiRect::axes(px(12), px(6)),
            ..default()
        },
        Surface::Ribbon,
        BackgroundColor(INK),
        children![label(atlas, title, 40.0, TEXT)],
    ));
    panel.spawn((Clock, label(atlas, "", 22.0, TEXT)));
    if let Some(recap) = shown.recap.as_ref().filter(|_| !shown.is_small) {
        if !shown.is_knocked_out
            && let Some(killer) = recap.killer()
        {
            panel.spawn(label(atlas, format!("Ucciso da {killer}"), 22.0, GOLD));
        }
        rows(panel, atlas, recap);
        let totals = recap.totals;
        let sums = format!(
            "Subiti {:.0}   Scudo {:.0}   Difese {:.0}\nCure {:.0}   Fatti {:.0}",
            totals.taken, totals.shielded, totals.stopped, totals.healed, totals.dealt
        );
        panel.spawn(label(atlas, sums, 18.0, MUTED));
    }
    if !shown.is_small {
        let loss = if shown.is_knocked_out {
            "Non perdi niente se ti rialzi. Se muori lasci gli oggetti a terra".to_owned()
        } else if shown.is_in_battle {
            String::new()
        } else {
            let minutes = SACK_TIME / 60.0;
            format!("Ciò che portavi resta a terra per {minutes:.0} minuti")
        };
        panel.spawn(label(atlas, loss, 18.0, TEXT));
    }
    if shown.confirming_death {
        panel.spawn(label(
            atlas,
            "Morendo lasci gli oggetti a terra. Confermi?",
            20.0,
            GOLD,
        ));
    }
    panel
        .spawn(Node {
            justify_content: JustifyContent::SpaceBetween,
            column_gap: px(10),
            ..default()
        })
        .with_children(|buttons| {
            if shown.confirming_death {
                text_button(buttons, atlas, "Annulla", SLOT).observe(
                    |_: On<PointerClick>, mut window: ResMut<DeathWindow>| {
                        window.confirming_death = false
                    },
                );
                text_button(buttons, atlas, "Conferma morte", RED).observe(
                    |click: On<PointerClick>, mut orders: MessageWriter<PlayerCommand>| {
                        if click.button == PointerButton::Primary {
                            orders.write(PlayerCommand::GiveUp);
                        }
                    },
                );
                return;
            }
            let size = if shown.is_small { "Mostra" } else { "Riduci" };
            text_button(buttons, atlas, size, SLOT).observe(
                |_: On<PointerClick>, mut window: ResMut<DeathWindow>| {
                    window.is_small = !window.is_small;
                },
            );
            if shown.is_knocked_out {
                text_button(buttons, atlas, "Muori", RED).observe(
                    |click: On<PointerClick>, mut window: ResMut<DeathWindow>| {
                        if click.button == PointerButton::Primary {
                            window.confirming_death = true;
                        }
                    },
                );
            }
            buttons
                .spawn(button_frame(SLOT))
                .observe(
                    |_: On<PointerClick>,
                     player: Query<(&Respawning, Has<KnockedOut>), With<LocalPlayer>>,
                     mut commands: MessageWriter<PlayerCommand>| {
                        // On the ground, or too early, the button does nothing.
                        if player
                            .iter()
                            .any(|(wait, is_knocked_out)| wait.0 <= 0.0 && !is_knocked_out)
                        {
                            commands.write(PlayerCommand::Respawn);
                        }
                    },
                )
                .with_child((ReturnText, label(atlas, "Rinasci", 22.0, MUTED)));
        });
}

fn rows(panel: &mut ChildSpawnerCommands, atlas: &Atlas, recap: &DamageRecap) {
    let most = recap.rows.first().map_or(1.0, |row| row.total).max(1.0);
    for (index, row) in recap.rows.iter().enumerate() {
        panel
            .spawn(Node {
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            })
            .with_children(|line| {
                line.spawn(label(atlas, row.name.clone(), 20.0, TEXT));
                let total = format!("{:.0}", row.total.ceil());
                line.spawn(label(atlas, total, 20.0, GOLD));
            });
        panel.spawn((
            Node {
                width: percent(row.total / most * 100.0),
                height: px(6),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(RED),
        ));
        panel
            .spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                column_gap: px(6),
                row_gap: px(4),
                ..default()
            })
            .with_children(|spells| {
                for spell in &row.spells {
                    let is_last = recap.last_blow == Some((index as u8, spell.cause));
                    chip(spells, atlas, spell, is_last);
                }
            });
    }
    if recap.others > 0.0 {
        let others = format!("Altri: {:.0}", recap.others.ceil());
        panel.spawn(label(atlas, others, 18.0, MUTED));
    }
    panel.spawn((Detail, label(atlas, "", 17.0, GOLD)));
}

/// One spell of one opponent: the mouse over it tells every blow.
fn chip(parent: &mut ChildSpawnerCommands, atlas: &Atlas, spell: &RecapSpell, is_last: bool) {
    let name = match spell.cause {
        Cause::Spell(spell) => spell.def().name,
        Cause::Attack => "attacco",
        Cause::Status(status) => status.def().name,
        Cause::Reflection => "danni riflessi",
    };
    let mut text = format!("{name} {:.0}", spell.total.ceil());
    if is_last {
        text.push_str("  (colpo finale)");
    }
    let moments: Vec<String> = spell
        .moments
        .iter()
        .map(|(ago, hits)| match hits {
            1 => format!("-{ago}s"),
            _ => format!("-{ago}s x{hits}"),
        })
        .collect();
    let detail = format!("{name}: colpi {}, {}", spell.hits, moments.join(" "));
    let color = if is_last { GOLD } else { MUTED };
    parent
        .spawn(button_frame(SLOT))
        .observe(
            move |_: On<PointerOver>, mut line: Single<&mut Text, With<Detail>>| {
                line.0.clone_from(&detail);
            },
        )
        .with_child(label(atlas, text, 17.0, color));
}

/// The clocks go on without building the window again.
pub(super) fn write_times(
    player: Single<(Option<&KnockedOut>, Option<&Respawning>), With<LocalPlayer>>,
    mut clocks: Query<&mut Text, (With<Clock>, Without<ReturnText>)>,
    mut buttons: Query<(&mut Text, &mut TextColor), With<ReturnText>>,
) {
    let (knocked_out, waiting) = *player;
    let clock = knocked_out.map_or_else(String::new, |knocked| {
        let left = knocked.left.max(0.0).ceil() as u32;
        format!("Ti rialzi tra {}:{:02}", left / 60, left % 60)
    });
    for mut text in &mut clocks {
        set_text(&mut text, clock.clone());
    }
    let (word, color) = match waiting.map(|waiting| waiting.0.max(0.0).ceil()) {
        Some(0.0) => ("Rinasci".to_owned(), TEXT),
        Some(left) => (format!("Rinasci tra {left:.0}"), MUTED),
        None => ("Rinasci".to_owned(), MUTED),
    };
    for (mut text, mut paint) in &mut buttons {
        set_text(&mut text, word.clone());
        paint.set_if_neq(TextColor(color));
    }
}
