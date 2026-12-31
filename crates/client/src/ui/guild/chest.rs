//! The tabs of the guild: how full they are and what each role may do with
//! them. The items move from the vault, in the city.

use bevy::{prelude::*, ui::UiGlobalTransform};

use super::{
    Act, Field, List, Painter, Step, on_click,
    parts::{self, checkbox, chip, column, grow, line_button, row, separator, small},
};
use crate::{
    config::{TAB_WEIGHT, VAULT_SLOTS},
    guilds::{Access, GuildCommand, GuildTabView, GuildView, Permission, Role},
    settings::Theme,
    ui::{
        INK, SLOT, gold_text, look_picker, number_text,
        style::{ROUND, paper_muted, paper_text},
        text_button,
    },
};

/// Width of each of the three columns of the access of a tab.
const COLUMN: f32 = 72.0;
const WEIGHT: Color = Color::srgb_u8(185, 138, 29);
const HEAVY: Color = Color::srgb_u8(200, 65, 75);

pub fn draw(
    painter: &Painter,
    parent: &mut ChildSpawnerCommands,
    view: &GuildView,
    place_of: &impl Fn(List) -> ScrollPosition,
) {
    parent.spawn(paper_text(
        painter.atlas,
        format!("Cassa: {}", gold_text(view.treasury)),
        22.0,
    ));
    parent
        .spawn((row(6.0), Pickable::IGNORE))
        .with_children(|line| {
            text_button(line, painter.atlas, "Deposita", SLOT)
                .observe(on_click(Act::OpenGoldTransfer { withdraw: false }));
            if view.has(Permission::WithdrawGold) {
                text_button(line, painter.atlas, "Preleva", SLOT)
                    .observe(on_click(Act::OpenGoldTransfer { withdraw: true }));
            }
        });
    let at = place_of(List::Chest);
    parts::list(parent, List::Chest, at, 3.0, Node::default(), |list| {
        if view.tabs.is_empty() {
            let text = "Il tuo ruolo non può vedere nessuna scheda.";
            list.spawn(paper_muted(painter.atlas, text, 20.0));
        }
        for tab in &view.tabs {
            line(painter, list, tab);
            if painter.shown.chosen.tab == Some(tab.id) {
                opened(painter, list, view, tab);
            }
        }
    });
    foot(painter, parent, view);
}

#[derive(Component)]
pub(super) struct Track(u64);

#[derive(Component)]
pub(super) struct Fill;

#[derive(Component)]
pub(super) struct Amount;

fn select_amount(
    x: f32,
    scale: f32,
    (track, node, transform): (&Track, &ComputedNode, &UiGlobalTransform),
    window: &mut super::GuildWindow,
) {
    let width = node.size().x * node.inverse_scale_factor();
    if width <= 0.0 {
        return;
    }
    let center = transform.translation.x * node.inverse_scale_factor();
    let part = ((x / scale - center) / width + 0.5).clamp(0.0, 1.0);
    let amount = (track.0 as f64 * f64::from(part)).round() as u64;
    window.gold_amount = amount.min(track.0).to_string();
    window.field = None;
}

pub(super) fn update_slider(
    window: Res<super::GuildWindow>,
    track: Single<&Track>,
    mut fill: Single<&mut Node, With<Fill>>,
    mut text: Single<&mut Text, With<Amount>>,
) {
    let available = track.into_inner().0;
    let amount = window.gold_amount.parse::<u64>().unwrap_or(0);
    let ratio = amount.min(available) as f32 / available.max(1) as f32;
    fill.width = percent(100.0 * ratio);
    let caption = if available == 0 {
        "Saldo esaurito".to_owned()
    } else if amount > available {
        "Importo superiore al saldo".to_owned()
    } else if amount == 0 {
        "Seleziona un importo".to_owned()
    } else {
        format!(
            "{:.0}%   ·   Saldo residuo: {}",
            ratio * 100.0,
            gold_text(available - amount)
        )
    };
    crate::ui::set_text(&mut text, caption);
}

pub(super) fn transfer(
    painter: &Painter,
    parent: &mut ChildSpawnerCommands,
    view: &GuildView,
    withdraw: bool,
) {
    let available = if withdraw {
        view.treasury
    } else {
        painter.shown.gold
    };
    parent.spawn(crate::ui::style::heading(
        painter.atlas,
        if withdraw {
            "Preleva dalla cassa"
        } else {
            "Deposita nella cassa"
        },
    ));
    let source = if withdraw {
        "Cassa della gilda"
    } else {
        "Portafoglio"
    };
    parent.spawn(crate::ui::label(
        painter.atlas,
        format!("{source}: {}", gold_text(available)),
        22.0,
        crate::ui::GOLD,
    ));
    painter.field(parent, Field::GoldAmount, column(0.0));
    parent
        .spawn((
            Track(available),
            Node {
                height: px(26),
                align_items: AlignItems::Center,
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(INK),
        ))
        .with_children(|track| {
            track
                .spawn((
                    Fill,
                    Node {
                        height: px(10),
                        width: px(0),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    BackgroundColor(WEIGHT),
                    Pickable::IGNORE,
                ))
                .with_child((
                    Node {
                        position_type: PositionType::Absolute,
                        right: px(-6),
                        top: px(-8),
                        width: px(12),
                        height: px(26),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    BackgroundColor(crate::ui::GOLD),
                    Pickable::IGNORE,
                ));
        })
        .observe(
            |press: On<PointerPress>,
             scale: Res<UiScale>,
             track: Single<(&Track, &ComputedNode, &UiGlobalTransform)>,
             mut window: ResMut<super::GuildWindow>| {
                if press.button == PointerButton::Primary {
                    select_amount(press.pointer.position.x, scale.0, *track, &mut window);
                }
            },
        )
        .observe(
            |drag: On<PointerDrag>,
             scale: Res<UiScale>,
             track: Single<(&Track, &ComputedNode, &UiGlobalTransform)>,
             mut window: ResMut<super::GuildWindow>| {
                if drag.button == PointerButton::Primary {
                    select_amount(drag.pointer.position.x, scale.0, *track, &mut window);
                }
            },
        );
    parent.spawn((
        Amount,
        crate::ui::label(painter.atlas, "", 20.0, crate::ui::TEXT),
    ));
    parent.spawn(row(8.0)).with_children(|line| {
        text_button(line, painter.atlas, "Annulla", SLOT).observe(on_click(Act::Step(Step::None)));
        text_button(line, painter.atlas, "Conferma", parts::go_color()).observe(on_click(
            Act::TransferGold {
                withdraw,
                available,
            },
        ));
    });
}

/// Icon, name, how many places and kilos, and both as bars.
fn line(painter: &Painter, list: &mut ChildSpawnerCommands, tab: &GuildTabView) {
    let is_chosen = painter.shown.chosen.tab == Some(tab.id);
    let used = usize::from(tab.used);
    let is_full = used >= VAULT_SLOTS || tab.weight >= TAB_WEIGHT * 0.9;
    let node = Node {
        padding: UiRect::axes(px(6), px(5)),
        ..row(8.0)
    };
    line_button(list, node, is_chosen)
        .observe(on_click(Act::Tab(tab.id)))
        .with_children(|line| {
            let look = &tab.look;
            look_picker::tile(line, painter.atlas, look.icon, look.color, 42.0, 36.0);
            line.spawn((
                Node {
                    row_gap: px(4),
                    flex_direction: FlexDirection::Column,
                    ..grow()
                },
                Pickable::IGNORE,
            ))
            .with_children(|words| {
                words
                    .spawn((row(8.0), Pickable::IGNORE))
                    .with_children(|first| {
                        first
                            .spawn((
                                Node {
                                    overflow: Overflow::clip(),
                                    ..grow()
                                },
                                Pickable::IGNORE,
                            ))
                            .with_child((
                                paper_text(painter.atlas, look.name.clone(), 20.0),
                                TextLayout::no_wrap(),
                            ));
                        let kilos = number_text(tab.weight.ceil() as u64);
                        let text = format!("{used}/{VAULT_SLOTS}    {kilos} kg");
                        if is_full {
                            let color = match painter.shown.theme {
                                Theme::Leather => Color::srgb_u8(196, 28, 58),
                                Theme::Iron => Color::srgb_u8(255, 132, 132),
                            };
                            first.spawn((
                                Text::new(text),
                                painter.atlas.interface_font(18.0),
                                TextColor(color),
                                Pickable::IGNORE,
                            ));
                        } else {
                            first.spawn(paper_muted(painter.atlas, text, 18.0));
                        }
                    });
                words
                    .spawn((row(4.0), Pickable::IGNORE))
                    .with_children(|bars| {
                        let part = used as f32 / VAULT_SLOTS as f32;
                        meter(bars, part, look_picker::fill(look.color));
                        let part = tab.weight / TAB_WEIGHT;
                        meter(bars, part, if is_full { HEAVY } else { WEIGHT });
                    });
            });
        });
}

fn meter(parent: &mut ChildSpawnerCommands, part: f32, color: Color) {
    parent
        .spawn((
            Node {
                height: px(10),
                border: px(2).all(),
                border_radius: BorderRadius::MAX,
                ..grow()
            },
            BackgroundColor(SLOT),
            BorderColor::all(INK),
            Pickable::IGNORE,
        ))
        .with_child((
            Node {
                width: percent(part.clamp(0.0, 1.0) * 100.0),
                height: percent(100),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(color),
            Pickable::IGNORE,
        ));
}

/// What is under the chosen tab.
fn opened(
    painter: &Painter,
    list: &mut ChildSpawnerCommands,
    view: &GuildView,
    tab: &GuildTabView,
) {
    let manages = view.has(Permission::ManageTabs);
    let node = Node {
        padding: UiRect::new(px(8), px(8), px(2), px(8)),
        border_radius: ROUND,
        ..column(4.0)
    };
    list.spawn((node, BackgroundColor(parts::TINT), Pickable::IGNORE))
        .with_children(|body| {
            if let Step::Tab { id, color, icon } = painter.shown.chosen.step
                && id == tab.id
            {
                editor(painter, body, view, tab, color, icon);
                return;
            }
            grid_line(body, |first| {
                first.spawn(paper_muted(painter.atlas, "", 18.0));
            })
            .with_children(|head| {
                for word in ["vede", "mette", "prende"] {
                    cell(head).with_child(paper_muted(painter.atlas, word, 18.0));
                }
            });
            for role in &view.roles {
                access(painter, body, view, tab, role);
            }
            if manages {
                body.spawn((
                    Node {
                        justify_content: JustifyContent::FlexEnd,
                        margin: px(4).top(),
                        ..row(6.0)
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|line| {
                    small(painter, line, "Nome e icona", SLOT)
                        .observe(on_click(Act::EditTab(tab.id)));
                });
            }
        });
}

/// A line of the table: what it is about, then the three columns.
fn grid_line<'a>(
    body: &'a mut ChildSpawnerCommands,
    first: impl FnOnce(&mut ChildSpawnerCommands),
) -> EntityCommands<'a> {
    let mut line = body.spawn((row(4.0), Pickable::IGNORE));
    line.with_children(|line| {
        line.spawn((
            Node {
                overflow: Overflow::clip(),
                ..grow()
            },
            Pickable::IGNORE,
        ))
        .with_children(first);
    });
    line
}

fn cell<'a>(line: &'a mut ChildSpawnerCommands) -> EntityCommands<'a> {
    line.spawn((
        Node {
            width: px(COLUMN),
            justify_content: JustifyContent::Center,
            flex_shrink: 0.0,
            ..default()
        },
        Pickable::IGNORE,
    ))
}

/// The square of a role and of one thing it may do with a tab.
#[derive(Component, Clone, Copy)]
pub struct AccessBox(pub crate::guilds::RoleId, pub usize);

fn access(
    painter: &Painter,
    body: &mut ChildSpawnerCommands,
    view: &GuildView,
    tab: &GuildTabView,
    role: &Role,
) {
    let now = tab
        .access
        .iter()
        .find(|(id, _)| *id == role.id)
        .map_or(Access::NONE, |(_, access)| *access);
    grid_line(body, |first| chip(painter, first, &role.name, role.color)).with_children(|line| {
        for (column, is_on) in [now.see, now.put, now.take].into_iter().enumerate() {
            let mut next = now;
            match column {
                // Who does not see neither puts nor takes.
                0 if is_on => next = Access::NONE,
                0 => next.see = true,
                1 => next.put = !is_on,
                _ => next.take = !is_on,
            }
            let next = next.normalized();
            let may = view.may_set_access(tab.id, role.id, next);
            cell(line).with_children(|cell| {
                let mut square = checkbox(cell, is_on, !may);
                square.insert(AccessBox(role.id, column));
                if may {
                    let command = GuildCommand::SetAccess {
                        tab: tab.id,
                        role: role.id,
                        access: next,
                    };
                    square.observe(on_click(Act::Ask(command)));
                }
            });
        }
    });
}

/// Name, icon, color and place of a tab, from anywhere.
fn editor(
    painter: &Painter,
    body: &mut ChildSpawnerCommands,
    view: &GuildView,
    tab: &GuildTabView,
    color: u8,
    icon: crate::items::catalog::ItemId,
) {
    separator(painter, body, "NOME, ICONA E COLORE");
    body.spawn((row(10.0), Pickable::IGNORE))
        .with_children(|line| {
            look_picker::tile(line, painter.atlas, icon, color, 66.0, 54.0);
            line.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(5),
                    ..grow()
                },
                Pickable::IGNORE,
            ))
            .with_children(|right| {
                painter.field(right, Field::TabName, column(0.0));
                look_picker::swatches(right, painter.atlas, color, 26.0, |swatch, number| {
                    swatch.observe(on_click(Act::Color(number)));
                });
            });
        });
    look_picker::icons(body, painter.atlas, icon, |cell, item| {
        cell.observe(on_click(Act::Emblem(item)));
    });
    body.spawn((
        Node {
            margin: px(4).top(),
            ..row(6.0)
        },
        Pickable::IGNORE,
    ))
    .with_children(|line| {
        let place = view.tabs.iter().position(|it| it.id == tab.id).unwrap_or(0);
        for (word, up, is_possible) in [
            ("Su", true, place > 0),
            ("Giù", false, place + 1 < view.tabs.len()),
        ] {
            if is_possible {
                small(painter, line, word, SLOT).observe(on_click(Act::MoveTab(tab.id, up)));
            }
        }
        parts::gap(line);
        small(painter, line, "Annulla", SLOT).observe(on_click(Act::Step(Step::None)));
        small(painter, line, "Salva", parts::go_color()).observe(on_click(Act::SaveTab));
    });
}

/// Where the items are moved, and buying another tab.
fn foot(painter: &Painter, parent: &mut ChildSpawnerCommands, view: &GuildView) {
    let may_buy = view.has(Permission::BuyTabs);
    parent
        .spawn((row(8.0), Pickable::IGNORE))
        .with_children(|line| {
            line.spawn((grow(), Pickable::IGNORE)).with_child({
                let text = if may_buy && !painter.shown.at_vault {
                    "Oggetti e nuove schede: dal Deposito, in città."
                } else {
                    "Gli oggetti si muovono dal Deposito, in città."
                };
                paper_muted(painter.atlas, text, 18.0)
            });
            if let Some(price) = painter.shown.tab_price
                && may_buy
                && painter.shown.at_vault
            {
                let text = format!("+ Aggiungi tab ({})", gold_text(price));
                text_button(line, painter.atlas, &text, SLOT).observe(on_click(Act::BuyTab(price)));
            }
        });
}
