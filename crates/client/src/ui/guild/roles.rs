//! The roles from the one that leads to the recruit, and what each may do. Who
//! cannot change one only reads it.

use bevy::prelude::*;

use super::{
    Act, Field, List, Painter, Step, Sure, on_click,
    parts::{self, checkbox, chip, dot, grow, line_button, row, separator, small},
};
use crate::{
    guilds::{GuildCommand, GuildView, Permission, Permissions, Role, RoleId},
    ui::{
        RED, SLOT, look_picker,
        style::{paper_muted, paper_text},
        text_button,
    },
};

const GROUPS: [(&str, &[Permission]); 3] = [
    (
        "PERSONE",
        &[
            Permission::Invite,
            Permission::Expel,
            Permission::AssignRoles,
        ],
    ),
    (
        "GILDA",
        &[
            Permission::ManageRoles,
            Permission::WriteMessage,
            Permission::ReadLog,
        ],
    ),
    (
        "CASSA",
        &[
            Permission::BuyTabs,
            Permission::ManageTabs,
            Permission::WithdrawGold,
        ],
    ),
];

pub fn draw(
    painter: &Painter,
    parent: &mut ChildSpawnerCommands,
    view: &GuildView,
    place_of: &impl Fn(List) -> ScrollPosition,
) {
    parent
        .spawn((
            Node {
                flex_grow: 1.0,
                min_height: px(0),
                column_gap: px(8),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|body| {
            ladder(painter, body, view, place_of(List::Roles));
            let chosen = painter.shown.chosen.role;
            let Some(role) = chosen.and_then(|id| view.role(id)) else {
                return;
            };
            body.spawn((
                Node {
                    width: px(2),
                    ..default()
                },
                BackgroundColor(parts::TINT.with_alpha(0.4)),
                Pickable::IGNORE,
            ));
            let kind = List::Role(chosen);
            parts::list(body, kind, place_of(kind), 4.0, grow(), |list| {
                detail(painter, list, view, role);
            });
        });
}

fn ladder(
    painter: &Painter,
    body: &mut ChildSpawnerCommands,
    view: &GuildView,
    at: ScrollPosition,
) {
    body.spawn((
        Node {
            width: px(156),
            flex_direction: FlexDirection::Column,
            row_gap: px(4),
            min_height: px(0),
            flex_shrink: 0.0,
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_children(|side| {
        // The list takes only what its roles need, up to what is free.
        side.spawn((
            List::Roles,
            at,
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(2),
                min_height: px(0),
                overflow: Overflow::scroll_y(),
                flex_shrink: 1.0,
                ..default()
            },
        ))
        .observe(crate::ui::scroll)
        .with_children(|list| {
            for role in &view.roles {
                let count = view.members.iter().filter(|it| it.role == role.id).count();
                let is_chosen = painter.shown.chosen.role == Some(role.id);
                let node = Node {
                    padding: UiRect::axes(px(4), px(3)),
                    ..row(6.0)
                };
                line_button(list, node, is_chosen)
                    .observe(on_click(Act::Role(role.id)))
                    .with_children(|line| {
                        dot(line, 14.0, look_picker::fill(role.color));
                        line.spawn((
                            Node {
                                overflow: Overflow::clip(),
                                ..grow()
                            },
                            Pickable::IGNORE,
                        ))
                        .with_child((
                            paper_text(painter.atlas, role.name.clone(), 18.0),
                            TextLayout::no_wrap(),
                        ));
                        line.spawn(paper_muted(painter.atlas, count.to_string(), 18.0));
                    });
            }
        });
        if view.may_add_role() {
            text_button(side, painter.atlas, "+ Ruolo", SLOT).observe(on_click(Act::AddRole));
        }
        parts::gap_down(side);
        let hint = "In alto chi comanda. Si cambia solo chi sta sotto.";
        side.spawn(paper_muted(painter.atlas, hint, 18.0));
    });
}

/// The command that changes one thing of a role and keeps the rest.
fn edit(role: &Role, color: u8, permissions: Permissions) -> Act {
    Act::Ask(GuildCommand::EditRole {
        role: role.id,
        name: role.name.clone(),
        color,
        permissions,
    })
}

fn detail(painter: &Painter, list: &mut ChildSpawnerCommands, view: &GuildView, role: &Role) {
    let may_edit = view.may_edit(role.id);
    // With a guild this says that the new name is not saved yet.
    let is_renamed = painter.shown.is_ready;
    list.spawn((row(4.0), Pickable::IGNORE))
        .with_children(|line| {
            if may_edit {
                let node = Node {
                    flex_direction: FlexDirection::Column,
                    ..grow()
                };
                painter.field(line, Field::RoleName, node);
            } else {
                chip(painter, line, &role.name, role.color);
                parts::gap(line);
            }
            if is_renamed {
                small(painter, line, "Salva", parts::go_color()).observe(on_click(Act::Rename));
                return;
            }
            for (word, up) in [("Su", true), ("Giù", false)] {
                if view.may_move(role.id, up) {
                    let command = GuildCommand::MoveRole { role: role.id, up };
                    small(painter, line, word, SLOT).observe(on_click(Act::Ask(command)));
                }
            }
        });
    if may_edit {
        look_picker::swatches(list, painter.atlas, role.color, 23.0, |swatch, color| {
            swatch.observe(on_click(edit(role, color, role.permissions)));
        });
    }
    for (title, permissions) in GROUPS {
        separator(painter, list, title);
        for &permission in permissions {
            let is_on = role.id == RoleId::LEADER || role.permissions.has(permission);
            let may_toggle = view.may_toggle(role.id, permission);
            list.spawn((row(8.0), Pickable::IGNORE))
                .with_children(|line| {
                    let mut square = checkbox(line, is_on, !may_toggle);
                    square.insert(PermissionBox(permission));
                    if may_toggle {
                        let permissions = if is_on {
                            role.permissions.without(permission)
                        } else {
                            role.permissions.with(permission)
                        };
                        square.observe(on_click(edit(role, role.color, permissions)));
                    }
                    line.spawn((grow(), Pickable::IGNORE))
                        .with_child(paper_text(painter.atlas, permission.name(), 18.0));
                });
        }
    }
    if !view.may_remove(role.id) {
        return;
    }
    if painter.shown.chosen.step == Step::Sure(Sure::RemoveRole(role.id)) {
        let question = format!("Cancellare {}? Chi lo ha torna Recluta.", role.name);
        let act = Act::Ask(GuildCommand::RemoveRole { role: role.id });
        parts::sure(painter, list, question, "Sì, cancella", act);
    } else {
        let node = Node {
            justify_content: JustifyContent::FlexEnd,
            margin: px(4).top(),
            ..row(0.0)
        };
        list.spawn((node, Pickable::IGNORE)).with_children(|line| {
            let step = Step::Sure(Sure::RemoveRole(role.id));
            small(painter, line, "Cancella ruolo", RED).observe(on_click(Act::Step(step)));
        });
    }
}

/// The square of a permission of the chosen role.
#[derive(Component, Clone, Copy)]
pub struct PermissionBox(pub Permission);
