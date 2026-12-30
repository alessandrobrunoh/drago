//! What the pages of the window share: its head, the small pieces of the mock
//! and the questions asked in place.

use bevy::prelude::*;

use super::{Act, List, Page, Painter, Step, on_click};
use crate::{
    settings::Theme,
    config::GUILD_MEMBERS,
    guilds::{GuildView, Permission},
    items::catalog::ItemId,
    ui::{
        EDGE, GOLD, GREEN, INK, Pressed, RED, SLOT, TEXT, button, button_frame, label,
        look_picker, scroll,
        style::{Surface, paper_muted, paper_text},
        text_button,
    },
};

/// A tint that darkens the paper of the leather and lightens the iron.
pub const TINT: Color = Color::srgba(0.52, 0.36, 0.22, 0.14);
const HOVER: Color = Color::srgba(0.52, 0.36, 0.22, 0.24);
const RULE: Color = Color::srgba(0.55, 0.40, 0.24, 0.4);
/// Size of the words of the small buttons.
const SMALL: f32 = 18.0;

/// Side by side, in the middle.
pub fn row(gap: f32) -> Node {
    Node {
        align_items: AlignItems::Center,
        column_gap: px(gap),
        flex_shrink: 0.0,
        ..default()
    }
}

pub fn column(gap: f32) -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(gap),
        flex_shrink: 0.0,
        ..default()
    }
}

/// Takes what is left.
pub fn grow() -> Node {
    Node {
        flex_grow: 1.0,
        flex_basis: px(0),
        min_width: px(0),
        ..default()
    }
}

pub fn gap(parent: &mut ChildSpawnerCommands) {
    parent.spawn((grow(), Pickable::IGNORE));
}

/// A list that takes the rest of the window and moves with the wheel.
pub fn list(
    parent: &mut ChildSpawnerCommands,
    list: List,
    position: ScrollPosition,
    gap: f32,
    node: Node,
    fill: impl FnOnce(&mut ChildSpawnerCommands),
) {
    parent
        .spawn((
            list,
            position,
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                min_height: px(0),
                min_width: px(0),
                row_gap: px(gap),
                overflow: Overflow::scroll_y(),
                ..node
            },
        ))
        .observe(scroll)
        .with_children(fill);
}

/// A line of a list that does something when clicked.
pub fn line_button<'a>(
    parent: &'a mut ChildSpawnerCommands,
    node: Node,
    is_chosen: bool,
) -> EntityCommands<'a> {
    let base = if is_chosen { TINT } else { Color::NONE };
    let edge = if is_chosen { EDGE } else { Color::NONE };
    let mut line = parent.spawn((
        Node {
            border: px(2).all(),
            flex_shrink: 0.0,
            ..node
        },
        BackgroundColor(base),
        BorderColor::all(edge),
    ));
    line.observe(
        |over: On<PointerOver>, mut colors: Query<&mut BackgroundColor>| {
            if let Ok(mut color) = colors.get_mut(over.event_target()) {
                color.0 = HOVER;
            }
        },
    )
    .observe(
        move |out: On<PointerOut>, mut colors: Query<&mut BackgroundColor>| {
            if let Ok(mut color) = colors.get_mut(out.event_target()) {
                color.0 = base;
            }
        },
    )
    .observe(|_: On<PointerClick>, mut pressed: MessageWriter<Pressed>| {
        pressed.write(Pressed);
    });
    line
}

/// A button lower than the others, for inside the lists.
pub fn small<'a>(
    painter: &Painter,
    parent: &'a mut ChildSpawnerCommands,
    text: &str,
    color: Color,
) -> EntityCommands<'a> {
    let mut entity = parent.spawn((
        button_frame(color),
        children![(
            label(painter.atlas, text, SMALL, TEXT),
            TextLayout::no_wrap()
        )],
    ));
    button(&mut entity, color);
    if color == SLOT {
        entity.insert(Surface::Button);
    }
    entity
}

/// A button that cannot be used now.
pub fn off(painter: &Painter, parent: &mut ChildSpawnerCommands, text: &str) {
    parent.spawn((
        button_frame(SLOT.with_alpha(0.45)),
        children![(
            label(painter.atlas, text, 20.0, TEXT.with_alpha(0.45)),
            TextLayout::no_wrap()
        )],
    ));
}

/// The green of a button that does something good, deep enough for white words.
pub fn go_color() -> Color {
    GREEN.darker(0.08)
}

/// The name of a role on its color.
pub fn chip(painter: &Painter, parent: &mut ChildSpawnerCommands, name: &str, color: u8) {
    parent
        .spawn((
            Node {
                border: px(2).all(),
                padding: UiRect::axes(px(8), px(1)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(look_picker::fill(color)),
            BorderColor::all(INK),
            Pickable::IGNORE,
        ))
        .with_child((
            label(painter.atlas, name, SMALL, Color::WHITE),
            TextLayout::no_wrap(),
        ));
}

/// A small square of a color.
pub fn dot(parent: &mut ChildSpawnerCommands, side: f32, color: Color) {
    parent.spawn((
        Node {
            width: px(side),
            height: px(side),
            border: px(2).all(),
            flex_shrink: 0.0,
            ..default()
        },
        BackgroundColor(color),
        BorderColor::all(INK),
        Pickable::IGNORE,
    ));
}

/// A title between two groups, with a rule to its right.
pub fn separator(painter: &Painter, parent: &mut ChildSpawnerCommands, text: impl Into<String>) {
    parent
        .spawn((
            Node {
                margin: px(2).top(),
                ..row(8.0)
            },
            Pickable::IGNORE,
        ))
        .with_children(|line| {
            line.spawn((
                paper_muted(painter.atlas, text, SMALL),
                TextLayout::no_wrap(),
            ));
            line.spawn((
                Node {
                    height: px(2),
                    ..grow()
                },
                BackgroundColor(RULE),
                Pickable::IGNORE,
            ));
        });
}

/// Where the squares of the tick are, inside a box of 18.
const TICK: [(f32, f32); 5] = [(2., 8.), (5., 11.), (8., 8.), (11., 5.), (13., 3.)];

/// A square that is on or off. A locked one only says which.
pub fn checkbox<'a>(
    parent: &'a mut ChildSpawnerCommands,
    is_on: bool,
    is_locked: bool,
) -> EntityCommands<'a> {
    let alpha = if is_locked { 0.45 } else { 1.0 };
    let fill = if is_on {
        GREEN.darker(0.06)
    } else {
        Color::srgba(0.45, 0.32, 0.2, 0.3)
    };
    let mut square = parent.spawn((
        Node {
            width: px(22),
            height: px(22),
            border: px(2).all(),
            flex_shrink: 0.0,
            ..default()
        },
        BackgroundColor(fill.with_alpha(fill.alpha() * alpha)),
        BorderColor::all(INK.with_alpha(alpha)),
    ));
    if !is_locked {
        button(&mut square, fill);
    }
    if is_on {
        square.with_children(|square| {
            for (x, y) in TICK {
                square.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(x),
                        top: px(y),
                        width: px(4),
                        height: px(4),
                        ..default()
                    },
                    BackgroundColor(Color::WHITE.with_alpha(alpha)),
                    Pickable::IGNORE,
                ));
            }
        });
    }
    square
}

/// A question asked where the thing was asked, with its two answers.
pub fn sure(
    painter: &Painter,
    parent: &mut ChildSpawnerCommands,
    question: String,
    yes: &str,
    act: Act,
) {
    parent
        .spawn((
            Node {
                border: px(2).all(),
                padding: UiRect::axes(px(8), px(6)),
                ..column(6.0)
            },
            BackgroundColor(RED.with_alpha(0.12)),
            BorderColor::all(RED.with_alpha(0.7)),
            Pickable::IGNORE,
        ))
        .with_children(|box_| {
            box_.spawn(paper_text(painter.atlas, question, 20.0));
            box_.spawn((
                Node {
                    justify_content: JustifyContent::FlexEnd,
                    ..row(8.0)
                },
                Pickable::IGNORE,
            ))
            .with_children(|answers| {
                small(painter, answers, "Annulla", SLOT).observe(on_click(Act::Step(Step::None)));
                small(painter, answers, yes, RED).observe(on_click(act));
            });
        });
}

/// Emblem, name, how many, and the way out.
pub fn header(painter: &Painter, parent: &mut ChildSpawnerCommands, view: &GuildView) {
    let online = view.members.iter().filter(|member| member.is_online).count();
    let count = view.members.len();
    let people = format!("{online} in linea     {count} di {GUILD_MEMBERS} membri");
    parent
        .spawn((
            Node {
                padding: UiRect::axes(px(8), px(4)),
                ..row(10.0)
            },
            Surface::Ribbon,
            Pickable::IGNORE,
        ))
        .with_children(|header| {
            look_picker::tile(header, painter.atlas, view.emblem, view.color, 58.0, 45.0);
            header
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: px(2),
                        overflow: Overflow::clip(),
                        ..grow()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|words| {
                    let size = if view.name.chars().count() > 18 {
                        22.0
                    } else {
                        30.0
                    };
                    words.spawn((
                        label(painter.atlas, view.name.clone(), size, GOLD),
                        TextLayout::no_wrap(),
                    ));
                    words.spawn((
                        label(painter.atlas, people, SMALL, TEXT),
                        TextLayout::no_wrap(),
                    ));
                });
            text_button(header, painter.atlas, "X", SLOT).observe(on_click(Act::Close));
        });
}

/// The message of the guild, with what who may write it or lead can change.
pub fn message(painter: &Painter, parent: &mut ChildSpawnerCommands, view: &GuildView) {
    if painter.shown.chosen.step == Step::Message {
        parent
            .spawn((row(6.0), Pickable::IGNORE))
            .with_children(|line| {
                painter.field(line, super::Field::Message, column_in_row());
                small(painter, line, "Salva", go_color()).observe(on_click(Act::SendMessage));
                small(painter, line, "X", SLOT).observe(on_click(Act::Step(Step::None)));
            });
        return;
    }
    let may_write = view.has(Permission::WriteMessage);
    let is_leader = view.is_leader();
    if view.message.is_empty() && !may_write && !is_leader {
        return;
    }
    parent
        .spawn((row(6.0), Pickable::IGNORE))
        .with_children(|line| {
            line.spawn((
                Node {
                    // Two lines, and no more.
                    max_height: px(40),
                    overflow: Overflow::clip(),
                    ..grow()
                },
                Pickable::IGNORE,
            ))
            .with_children(|words| {
                if view.message.is_empty() {
                    words.spawn(paper_muted(painter.atlas, "Nessun messaggio", SMALL));
                } else {
                    let text = format!("\"{}\"", view.message);
                    words.spawn(paper_text(painter.atlas, text, SMALL));
                }
            });
            if may_write {
                small(painter, line, "Cambia", SLOT).observe(on_click(Act::WriteMessage));
            }
            if is_leader {
                let step = Step::Emblem {
                    color: view.color,
                    emblem: view.emblem,
                };
                small(painter, line, "Stemma", SLOT).observe(on_click(Act::Step(step)));
            }
        });
}

fn column_in_row() -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        ..grow()
    }
}

/// The color and the emblem, in place of the page.
pub fn emblem_editor(
    painter: &Painter,
    parent: &mut ChildSpawnerCommands,
    color: u8,
    emblem: ItemId,
) {
    separator(painter, parent, "COLORE E STEMMA");
    parent
        .spawn((row(12.0), Pickable::IGNORE))
        .with_children(|line| {
            look_picker::tile(line, painter.atlas, emblem, color, 94.0, 72.0);
            look_picker::swatches(line, painter.atlas, color, 30.0, |swatch, number| {
                swatch.observe(on_click(Act::Color(number)));
            });
        });
    look_picker::icons(parent, painter.atlas, emblem, |cell, item| {
        cell.observe(on_click(Act::Emblem(item)));
    });
    parent
        .spawn((
            Node {
                justify_content: JustifyContent::FlexEnd,
                margin: px(6).top(),
                ..row(8.0)
            },
            Pickable::IGNORE,
        ))
        .with_children(|line| {
            text_button(line, painter.atlas, "Annulla", SLOT)
                .observe(on_click(Act::Step(Step::None)));
            let command = crate::guilds::GuildCommand::SetLook { color, emblem };
            text_button(line, painter.atlas, "Salva", go_color())
                .observe(on_click(Act::Ask(command)));
        });
    gap_down(parent);
}

/// Pushes what follows to the bottom of the window.
pub fn gap_down(parent: &mut ChildSpawnerCommands) {
    parent.spawn((
        Node {
            flex_grow: 1.0,
            ..default()
        },
        Pickable::IGNORE,
    ));
}

/// The four pages. The log is only for who may read it.
pub fn pages(painter: &Painter, parent: &mut ChildSpawnerCommands, view: &GuildView) {
    parent
        .spawn((row(4.0), Pickable::IGNORE))
        .with_children(|line| {
            for (page, icon, name) in [
                (Page::Members, ItemId::LeatherJacket, "Membri"),
                (Page::Roles, ItemId::FieldBanner, "Ruoli"),
                (Page::Chest, ItemId::LightWood, "Cassa"),
                (Page::Log, ItemId::FameElixir, "Registro"),
            ] {
                if page == Page::Log && !view.has(Permission::ReadLog) {
                    continue;
                }
                let (surface, ink) = if painter.shown.chosen.page == page {
                    (Surface::Ribbon, GOLD)
                } else {
                    (Surface::Button, TEXT)
                };
                let mut tab = line.spawn((button_frame(SLOT), surface));
                tab.insert(Node {
                    height: px(34),
                    border: px(2).all(),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    column_gap: px(4),
                    flex_grow: 1.0,
                    ..default()
                });
                tab.with_children(|tab| {
                    tab.spawn(look_picker::picture(painter.atlas, icon, 18.0));
                    tab.spawn((
                        label(painter.atlas, name, 20.0, ink),
                        TextLayout::no_wrap(),
                    ));
                });
                button(&mut tab, SLOT);
                tab.observe(on_click(Act::Turn(page)));
            }
        });
}

/// What the server said about the last request.
pub fn answer(painter: &Painter, parent: &mut ChildSpawnerCommands) {
    let Some(answer) = &painter.shown.chosen.answer else {
        return;
    };
    let (text, is_good) = match answer {
        Ok(text) => (text, true),
        Err(text) => (text, false),
    };
    // On paper in one theme and on iron in the other.
    let color = match (painter.shown.theme, is_good) {
        (Theme::Leather, true) => Color::srgb_u8(38, 112, 46),
        (Theme::Leather, false) => Color::srgb_u8(176, 30, 42),
        (Theme::Iron, true) => Color::srgb_u8(134, 218, 120),
        (Theme::Iron, false) => Color::srgb_u8(255, 132, 132),
    };
    parent.spawn((
        Text::new(text.clone()),
        painter.atlas.interface_font(SMALL),
        TextColor(color),
        Pickable::IGNORE,
    ));
}
