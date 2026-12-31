//! What the window shows to who has no guild: the invitation, if there is one,
//! and how to found one.

use bevy::prelude::*;

use super::{
    Act, Field, Painter,
    invitation::InvitationLeft,
    on_click,
    parts::{self, column, grow, row, separator},
};
use crate::{
    config::GUILD_PRICE,
    guilds::{GuildCommand, is_guild_name},
    ui::{
        GOLD, SLOT, gold_text, label, look_picker, number_text,
        style::{Surface, paper_muted, paper_text},
        text_button,
    },
};

fn title(painter: &Painter, parent: &mut ChildSpawnerCommands) {
    parent
        .spawn((
            Node {
                padding: UiRect::axes(px(10), px(6)),
                ..row(10.0)
            },
            Surface::Ribbon,
            Pickable::IGNORE,
        ))
        .with_children(|header| {
            header.spawn((grow(), Pickable::IGNORE)).with_child(label(
                painter.atlas,
                "Gilda",
                30.0,
                GOLD,
            ));
            text_button(header, painter.atlas, "X", SLOT).observe(on_click(Act::Close));
        });
}

/// Alone there is nobody to found a guild with.
pub fn alone(painter: &Painter, parent: &mut ChildSpawnerCommands) {
    title(painter, parent);
    let text = "Le gilde esistono solo nel mondo condiviso.";
    parent.spawn(paper_text(painter.atlas, text, 20.0));
}

pub fn draw(painter: &Painter, parent: &mut ChildSpawnerCommands) {
    let shown = painter.shown;
    title(painter, parent);
    if let Some((by, guild, color, emblem)) = &shown.invitation {
        parent
            .spawn((
                Node {
                    border: px(2).all(),
                    padding: px(8).all(),
                    ..row(10.0)
                },
                BackgroundColor(parts::TINT),
                BorderColor::all(crate::ui::EDGE),
                Pickable::IGNORE,
            ))
            .with_children(|card| {
                look_picker::tile(card, painter.atlas, *emblem, *color, 58.0, 45.0);
                card.spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: px(4),
                        ..grow()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|words| {
                    let text = format!("{by} ti invita in");
                    words.spawn(paper_text(painter.atlas, text, 20.0));
                    words.spawn(paper_text(painter.atlas, guild.clone(), 28.0));
                    words
                        .spawn((row(8.0), Pickable::IGNORE))
                        .with_children(|answers| {
                            text_button(answers, painter.atlas, "Entra", parts::go_color())
                                .observe(on_click(Act::Accept(true)));
                            text_button(answers, painter.atlas, "Rifiuta", SLOT)
                                .observe(on_click(Act::Accept(false)));
                            answers.spawn((InvitationLeft, paper_muted(painter.atlas, "", 18.0)));
                        });
                });
            });
    }
    let text = if shown.invitation.is_some() {
        "OPPURE CREANE UNA"
    } else {
        "CREA UNA GILDA"
    };
    separator(painter, parent, text);
    let chosen = &shown.chosen;
    parent
        .spawn((row(12.0), Pickable::IGNORE))
        .with_children(|line| {
            look_picker::tile(line, painter.atlas, chosen.emblem, chosen.color, 94.0, 72.0);
            line.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(5),
                    ..grow()
                },
                Pickable::IGNORE,
            ))
            .with_children(|right| {
                right.spawn(paper_muted(painter.atlas, "Nome", 18.0));
                painter.field(right, Field::GuildName, column(0.0));
                look_picker::swatches(right, painter.atlas, chosen.color, 28.0, |swatch, color| {
                    swatch.observe(on_click(Act::Color(color)));
                });
            });
        });
    parent.spawn(paper_muted(painter.atlas, "Stemma", 18.0));
    look_picker::icons(parent, painter.atlas, chosen.emblem, |cell, item| {
        cell.observe(on_click(Act::Emblem(item)));
    });
    parent
        .spawn((
            Node {
                margin: px(4).top(),
                ..row(8.0)
            },
            Pickable::IGNORE,
        ))
        .with_children(|line| {
            line.spawn(paper_text(painter.atlas, gold_text(GUILD_PRICE), 22.0));
            let had = format!("(ne hai {})", number_text(shown.gold));
            line.spawn(paper_muted(painter.atlas, had, 18.0));
            parts::gap(line);
            if shown.is_ready {
                text_button(line, painter.atlas, "Crea la gilda", parts::go_color()).observe(found);
            } else {
                parts::off(painter, line, "Crea la gilda");
            }
        });
    let hint = "Il nome va da 3 a 24 caratteri: lettere, cifre e spazi.";
    parent.spawn(paper_muted(painter.atlas, hint, 18.0));
    parts::answer(painter, parent);
}

/// Reads the name when it is clicked: it may have changed since the window was
/// built.
fn found(mut click: On<PointerClick>, mut doing: super::Doing) {
    click.propagate(false);
    let name = doing.window.guild_name.trim().to_owned();
    if click.button == PointerButton::Primary && is_guild_name(&name) {
        let chosen = &doing.window.chosen;
        let command = GuildCommand::Create {
            name,
            color: chosen.color,
            emblem: chosen.emblem,
        };
        doing.apply(Act::Ask(command));
    }
}
