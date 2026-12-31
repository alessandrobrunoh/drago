//! Everybody of the guild, who is playing first. Clicking one shows what can be
//! done with them, and nothing else.

use bevy::prelude::*;

use super::{
    Act, List, Painter, Step, Sure, on_click,
    parts::{self, chip, dot, grow, line_button, row, separator, small},
    when,
};
use crate::{
    guilds::{GuildCommand, GuildView, MemberView, Permission},
    ui::{
        GREEN, RED, SLOT,
        style::{paper_muted, paper_text},
        text_button,
    },
};

/// The dot of who is away.
const AWAY: Color = Color::srgb_u8(140, 132, 165);

pub fn draw(
    painter: &Painter,
    parent: &mut ChildSpawnerCommands,
    view: &GuildView,
    place_of: &impl Fn(List) -> ScrollPosition,
) {
    let mut people: Vec<&MemberView> = view.members.iter().collect();
    people.sort_by(|a, b| {
        let rank = |member: &MemberView| view.rank(member.role);
        (!a.is_online, rank(a), &a.name).cmp(&(!b.is_online, rank(b), &b.name))
    });
    let online = people.iter().filter(|member| member.is_online).count();
    let (here, away) = people.split_at(online);
    let at = place_of(List::Members);
    parts::list(parent, List::Members, at, 1.0, Node::default(), |list| {
        for (title, group) in [("IN LINEA", here), ("VIA", away)] {
            if group.is_empty() {
                continue;
            }
            separator(painter, list, format!("{title} {}", group.len()));
            for member in group {
                person(painter, list, view, member);
            }
        }
    });
    foot(painter, parent, view);
}

fn person(
    painter: &Painter,
    list: &mut ChildSpawnerCommands,
    view: &GuildView,
    member: &MemberView,
) {
    let is_chosen = painter.shown.chosen.member == Some(member.id);
    let node = Node {
        padding: UiRect::axes(px(8), px(4)),
        ..row(8.0)
    };
    line_button(list, node, is_chosen)
        .observe(on_click(Act::Member(member.id)))
        .with_children(|line| {
            dot(line, 10.0, if member.is_online { GREEN } else { AWAY });
            line.spawn((
                Node {
                    column_gap: px(6),
                    overflow: Overflow::clip(),
                    ..grow()
                },
                Pickable::IGNORE,
            ))
            .with_children(|name| {
                if member.is_online {
                    name.spawn((
                        paper_text(painter.atlas, member.name.clone(), 20.0),
                        TextLayout::no_wrap(),
                    ));
                } else {
                    name.spawn((
                        paper_muted(painter.atlas, member.name.clone(), 20.0),
                        TextLayout::no_wrap(),
                    ));
                }
                if member.id == view.me {
                    name.spawn((
                        paper_muted(painter.atlas, "(tu)", 18.0),
                        TextLayout::no_wrap(),
                    ));
                }
            });
            if !member.is_online {
                let age = when::ago(painter.now.saturating_sub(member.last_seen));
                line.spawn((paper_muted(painter.atlas, age, 18.0), TextLayout::no_wrap()));
            }
            if let Some(role) = view.role(member.role) {
                chip(painter, line, &role.name, role.color);
            }
        });
    if is_chosen {
        actions(painter, list, view, member);
    }
}

/// Only what this member may do with that one.
fn actions(
    painter: &Painter,
    list: &mut ChildSpawnerCommands,
    view: &GuildView,
    member: &MemberView,
) {
    let id = member.id;
    let name = &member.name;
    match painter.shown.chosen.step {
        Step::Sure(Sure::Expel(who)) if who == id => {
            let question = format!("Espellere {name} dalla gilda?");
            let act = Act::Ask(GuildCommand::Expel { member: id });
            parts::sure(painter, list, question, "Sì, espelli", act);
            return;
        }
        Step::Sure(Sure::GiveCommand(who)) if who == id => {
            let below = view.roles.get(1).map_or("Recluta", |role| &role.name);
            let question = format!("Dare il comando a {name}? Tu diventi {below}.");
            let act = Act::Ask(GuildCommand::GiveCommand { member: id });
            parts::sure(painter, list, question, "Sì, cedi il comando", act);
            return;
        }
        _ => {}
    }
    let roles: Vec<_> = view
        .roles
        .iter()
        .filter(|role| role.id != member.role && view.may_give(id, role.id))
        .collect();
    let companion = painter.shown.companions.contains(name);
    let may_party = member.is_online && id != view.me && !companion;
    let may_lead = view.is_leader() && id != view.me;
    let may_expel = view.may_expel(id);
    if !may_party && !may_lead && !may_expel && roles.is_empty() {
        return;
    }
    let wrap = Node {
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(5),
        padding: UiRect::new(px(10), px(2), px(2), px(4)),
        ..row(6.0)
    };
    if painter.shown.chosen.step == Step::PickRole && !roles.is_empty() {
        list.spawn((wrap, Pickable::IGNORE)).with_children(|line| {
            line.spawn(paper_muted(painter.atlas, "Diventa", 18.0));
            for role in roles {
                let command = GuildCommand::SetRole {
                    member: id,
                    role: role.id,
                };
                small(
                    painter,
                    line,
                    &role.name,
                    crate::ui::look_picker::fill(role.color),
                )
                .observe(on_click(Act::Ask(command)));
            }
            small(painter, line, "Annulla", SLOT).observe(on_click(Act::Step(Step::None)));
        });
        return;
    }
    list.spawn((wrap, Pickable::IGNORE)).with_children(|line| {
        if may_party {
            small(painter, line, "Invita nel gruppo", SLOT)
                .observe(on_click(Act::AskParty(name.clone())));
        }
        if !roles.is_empty() {
            small(painter, line, "Cambia ruolo", SLOT).observe(on_click(Act::Step(Step::PickRole)));
        }
        if may_lead {
            small(painter, line, "Dai il comando", SLOT)
                .observe(on_click(Act::Step(Step::Sure(Sure::GiveCommand(id)))));
        }
        parts::gap(line);
        if may_expel {
            small(painter, line, "Espelli", RED)
                .observe(on_click(Act::Step(Step::Sure(Sure::Expel(id)))));
        }
    });
}

/// Inviting and leaving.
fn foot(painter: &Painter, parent: &mut ChildSpawnerCommands, view: &GuildView) {
    match painter.shown.chosen.step {
        Step::Sure(Sure::Leave) => {
            let question = format!("Lasciare la gilda {}?", view.name);
            let act = Act::Ask(GuildCommand::Leave);
            parts::sure(painter, parent, question, "Sì, esci", act);
            return;
        }
        Step::Sure(Sure::Disband) => {
            let question = format!("Sciogliere {}? Non si torna indietro.", view.name);
            let act = Act::Ask(GuildCommand::Disband);
            parts::sure(painter, parent, question, "Sì, sciogli", act);
            return;
        }
        _ => {}
    }
    parent
        .spawn((
            Node {
                justify_content: JustifyContent::FlexEnd,
                ..row(6.0)
            },
            Pickable::IGNORE,
        ))
        .with_children(|line| {
            if view.has(Permission::Invite) {
                text_button(line, painter.atlas, "Invita un membro", parts::go_color())
                    .observe(on_click(Act::Step(Step::InviteMember)));
            }
            line.spawn((grow(), Pickable::IGNORE));
            if view.is_leader() {
                text_button(line, painter.atlas, "Sciogli", SLOT)
                    .observe(on_click(Act::Step(Step::Sure(Sure::Disband))));
            }
            // The last one cannot leave, only disband.
            if view.members.len() > 1 {
                text_button(line, painter.atlas, "Esci", SLOT)
                    .observe(on_click(Act::Step(Step::Sure(Sure::Leave))));
            }
        });
}
