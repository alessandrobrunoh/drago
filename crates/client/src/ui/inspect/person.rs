//! A person seen from near: they stand in the middle, with what they wear around
//! them. On the left, for who wants them, the spells they chose or the card of a
//! piece.

use bevy::prelude::*;
use drago_rules::combat::history::{History, HistoryRequest, Report};

use super::{
    super::{
        EDGE, GOLD, INK, MUTED, SLOT, TEXT, button, hero_of, item_card, label, panel,
        rarity_color::rarity_color,
        rarity_frame::rarity_frame,
        runic::{Socket, on_seal, rune_name, rune_on, rune_picture, rune_role},
        style::{INNER, ROUND, Surface},
        text_button,
    },
    InspectWindow,
};
use crate::{
    actors::{Player, Position},
    combat::spells::SpellId,
    dungeons::{self, masquerade::Guise},
    fame::Fame,
    guilds::GuildTag,
    items::{
        catalog::{Rune, Slot},
        inventory::{Item, SpellKey, Worn},
        worn_piece::WornPiece,
    },
    keys::{Action, KeyText},
    online::LocalPlayer,
    render::{
        atlas::{Atlas, Sheet, item_icon, spell_icon},
        portraits,
        scene::shapes::Hero,
    },
    settings::Settings,
    state::AppState,
};

const HEIGHT: f32 = 548.0;
const WIDTH: f32 = 540.0;
const SPELLS_WIDTH: f32 = 500.0;
const SEAL: f32 = 88.0;
/// The square of a piece. The weapon has a larger one: it tells the most.
const PIECE: f32 = 66.0;
const WEAPON: f32 = 90.0;
/// Room for a piece and its name.
const COLUMN: f32 = 132.0;

/// Piece whose card is open, instead of the spells.
#[derive(Resource, Default)]
pub(super) struct ShownPiece(Option<Slot>, bool, bool, Option<i64>, Option<(bool, usize)>);

/// What is on the screen. It is drawn again only when it changes.
#[derive(Component, Clone, PartialEq)]
pub(super) struct PersonPage {
    entity: Entity,
    name: String,
    worn: Vec<WornPiece>,
    card: Option<Slot>,
    has_spells: bool,
    guild: Option<GuildTag>,
    guild_open: bool,
    own_fame: Option<u64>,
    history: Option<History>,
    history_open: bool,
    report: Option<i64>,
    equipment: Option<(bool, usize)>,
}

#[derive(Component)]
struct SpellTitle;

#[derive(Component)]
struct SpellText;

/// Whether one can see all that somebody wears. In a dungeon nobody shows it, or
/// it would find who wears a mask.
pub(super) fn is_open_book(is_player: bool, has_guise: bool, is_in_dungeon: bool) -> bool {
    is_player && !has_guise && !is_in_dungeon
}

pub(super) fn draw(
    mut commands: Commands,
    atlas: Res<Atlas>,
    settings: Res<Settings>,
    window: Res<InspectWindow>,
    mut card: ResMut<ShownPiece>,
    people: Query<(&Player, Has<Guise>, Option<&Worn>, Option<&GuildTag>)>,
    me: Single<(Entity, &Position, Option<&Fame>), With<LocalPlayer>>,
    pages: Query<(Entity, &PersonPage)>,
    history: Res<History>,
    online: Option<Res<crate::net::Online>>,
    mut requests: MessageWriter<HistoryRequest>,
) {
    let old = pages.iter().next();
    let (own, position, fame) = *me;
    let is_in_dungeon = dungeons::Slot::at(position.0).is_some();
    let shown = window
        .0
        .and_then(|entity| Some((entity, people.get(entity).ok()?)))
        .filter(|(_, (_, has_guise, _, _))| is_open_book(true, *has_guise, is_in_dungeon));
    if shown.map(|(entity, _)| entity) != old.map(|(_, page)| page.entity) {
        card.0 = None;
        card.1 = false;
        card.2 = false;
        card.3 = None;
        card.4 = None;
        if online.is_some() && shown.is_some_and(|(entity, _)| entity == own) {
            requests.write(HistoryRequest);
        }
    }
    let page = shown.map(|(entity, (player, _, worn, guild))| {
        let worn = worn.map(|worn| worn.0.clone()).unwrap_or_default();
        PersonPage {
            entity,
            name: player.name.clone(),
            card: card.0.filter(|slot| piece(&worn, *slot).is_some()),
            worn,
            has_spells: settings.inspects_spells,
            guild: guild.cloned(),
            guild_open: card.1,
            own_fame: (entity == own).then(|| fame.map_or(0, |fame| fame.0)),
            history: (entity == own && online.is_some()).then(|| history.clone()),
            history_open: card.2,
            report: card.3,
            equipment: card.4,
        }
    });
    if old.map(|(_, page)| page) == page.as_ref() {
        return;
    }
    for (old, _) in &pages {
        commands.entity(old).despawn();
    }
    if let Some(page) = page {
        spawn(&mut commands, &atlas, page);
    }
}

pub(super) fn receive_history(mut incoming: MessageReader<History>, mut history: ResMut<History>) {
    if let Some(new) = incoming.read().last() {
        *history = new.clone();
    }
}

fn piece(worn: &[WornPiece], slot: Slot) -> Option<&WornPiece> {
    worn.iter().find(|piece| piece.id.def().slot == Some(slot))
}

/// The same item as in the bag of its owner, without how worn it is.
fn item_of(piece: &WornPiece) -> Item {
    let mut item = Item::new(piece.id);
    item.rarity = piece.rarity;
    (item.rune, item.rune_broken) = (piece.rune, piece.is_rune_broken);
    for spell in &piece.spells {
        item.choose(*spell);
    }
    item
}

fn spawn(commands: &mut Commands, atlas: &Atlas, page: PersonPage) {
    let weapon = piece(&page.worn, Slot::Weapon).map(item_of);
    // The weapons of before have no rune, and no seal.
    let socket = weapon.and_then(Socket::of);
    let color = socket.map_or(EDGE, Socket::color);
    let shown = page.card.and_then(|slot| piece(&page.worn, slot));
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: px(0),
                bottom: px(0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            GlobalZIndex(2),
            Pickable::IGNORE,
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|row| {
            if let Some(guild) = page.guild.as_ref().filter(|_| page.guild_open) {
                row.spawn(panel(Node {
                    width: px(320),
                    ..default()
                }))
                .with_children(|window| {
                    window.spawn(label(atlas, "Gilda", 24.0, TEXT));
                    window.spawn(super::super::look_picker::picture(
                        atlas,
                        guild.emblem,
                        60.0,
                    ));
                    window.spawn(label(atlas, &guild.name, 28.0, GOLD));
                    text_button(window, atlas, "Torna al profilo", SLOT).observe(
                        |_: On<PointerClick>, mut shown: ResMut<ShownPiece>| shown.1 = false,
                    );
                });
                return;
            }
            if let Some(fame) = page.own_fame {
                row.spawn(panel(Node {
                    width: px(WIDTH),
                    ..default()
                }))
                .with_children(|window| {
                    window.spawn(label(
                        atlas,
                        if page.name.is_empty() {
                            "Personaggio"
                        } else {
                            page.name.as_str()
                        },
                        28.0,
                        GOLD,
                    ));
                    guild_button(window, atlas, &page);
                    window.spawn(label(
                        atlas,
                        format!("Fama totale: {}", super::super::number_text(fame)),
                        24.0,
                        TEXT,
                    ));
                    if let Some(history) = &page.history {
                        draw_history(window, atlas, &page, history);
                    }
                    text_button(window, atlas, "Chiudi", SLOT).observe(
                        |_: On<PointerClick>, mut inspect: ResMut<InspectWindow>| inspect.0 = None,
                    );
                });
                return;
            }
            let is_open = shown.is_some() || page.has_spells;
            spawn_tab(row, atlas, socket, color, is_open);
            if let Some(piece) = shown {
                item_card::draw_of_another(row, atlas, item_of(piece));
            } else if page.has_spells {
                spawn_spells(row, atlas, &page.worn, weapon);
            }
            spawn_body(row, atlas, &page, socket, color);
            if !is_open {
                row.spawn((
                    Node {
                        width: px(44),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    Pickable::IGNORE,
                ));
            }
        })
        .insert(page);
}

fn draw_history(
    window: &mut ChildSpawnerCommands,
    atlas: &Atlas,
    page: &PersonPage,
    history: &History,
) {
    window.spawn(label(
        atlas,
        format!("Kill: {}   Morti: {}", history.kills, history.deaths),
        22.0,
        TEXT,
    ));
    text_button(
        window,
        atlas,
        if page.history_open {
            "Riepilogo"
        } else {
            "Scontri recenti"
        },
        SLOT,
    )
    .observe(
        |_: On<PointerClick>,
         mut shown: ResMut<ShownPiece>,
         mut out: MessageWriter<HistoryRequest>| {
            shown.2 = !shown.2;
            shown.3 = None;
            shown.4 = None;
            if shown.2 {
                out.write(HistoryRequest);
            }
        },
    );
    if !page.history_open {
        return;
    }
    window
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(6),
                max_height: px(310),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            ScrollPosition::default(),
        ))
        .observe(super::super::scroll)
        .with_children(|list| {
            if let Some(report) = history.recent.iter().find(|it| Some(it.id) == page.report) {
                draw_report(list, atlas, page, report);
                text_button(list, atlas, "Torna agli scontri", SLOT).observe(
                    |_: On<PointerClick>, mut shown: ResMut<ShownPiece>| {
                        shown.3 = None;
                        shown.4 = None;
                    },
                );
            } else {
                if history.recent.is_empty() {
                    list.spawn(label(atlas, "Nessuno scontro registrato", 20.0, MUTED));
                }
                for report in &history.recent {
                    let id = report.id;
                    let title = format!(
                        "{} → {}",
                        report.killer.as_deref().unwrap_or("Mondo"),
                        report.victim
                    );
                    text_button(list, atlas, &title, SLOT).observe(
                        move |_: On<PointerClick>, mut shown: ResMut<ShownPiece>| {
                            shown.3 = Some(id)
                        },
                    );
                }
            }
        });
}

fn draw_report(list: &mut ChildSpawnerCommands, atlas: &Atlas, page: &PersonPage, report: &Report) {
    list.spawn(label(
        atlas,
        format!("Fama guadagnata: {}", report.fame_awarded),
        22.0,
        GOLD,
    ));
    for (killer, name, items) in [
        (false, report.victim.as_str(), &report.victim_equipment),
        (
            true,
            report.killer.as_deref().unwrap_or("Mondo"),
            &report.killer_equipment,
        ),
    ] {
        list.spawn(label(atlas, name, 22.0, TEXT));
        for (index, item) in items.iter().enumerate() {
            let (title, spells) = item.split_once(": ").unwrap_or((item.as_str(), ""));
            text_button(list, atlas, title, SLOT).observe(
                move |_: On<PointerClick>, mut shown: ResMut<ShownPiece>| {
                    shown.4 = Some((killer, index))
                },
            );
            if page.equipment == Some((killer, index)) && !spells.is_empty() {
                list.spawn(label(atlas, spells, 20.0, TEXT));
            }
        }
    }
}

/// Opens and closes what is on the left. It has the rune, which is then known
/// without opening anything.
fn spawn_tab(
    row: &mut ChildSpawnerCommands,
    atlas: &Atlas,
    socket: Option<Socket>,
    color: Color,
    is_open: bool,
) {
    let mut tab = row.spawn((
        Node {
            width: px(44),
            height: px(92),
            margin: px(200).top(),
            border: px(3).all(),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            flex_shrink: 0.0,
            ..default()
        },
        BorderColor::all(color),
    ));
    button(&mut tab, INK);
    tab.observe(
        |_: On<PointerClick>, mut card: ResMut<ShownPiece>, mut settings: ResMut<Settings>| {
            // From a card one goes back to what there was before.
            if card.0.take().is_none() {
                settings.inspects_spells = !settings.inspects_spells;
            }
        },
    )
    .with_children(|tab| {
        if let Some((rune, is_broken)) =
            socket.and_then(|socket| Some((socket.rune?, socket.is_broken)))
        {
            tab.spawn(rune_picture(atlas, rune, is_broken, 34.0));
        }
        let arrow = if is_open { ">" } else { "<" };
        tab.spawn(label(atlas, arrow, 34.0, GOLD));
    });
}

fn column(width: f32) -> Node {
    Node {
        width: px(width),
        height: percent(100),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::SpaceEvenly,
        flex_shrink: 0.0,
        ..default()
    }
}

fn strip(color: Color) -> impl Bundle {
    (
        Node {
            height: px(6),
            flex_shrink: 0.0,
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BackgroundColor(color),
        Pickable::IGNORE,
    )
}

fn spawn_body(
    row: &mut ChildSpawnerCommands,
    atlas: &Atlas,
    page: &PersonPage,
    socket: Option<Socket>,
    color: Color,
) {
    row.spawn(panel(Node {
        width: px(WIDTH),
        height: px(HEIGHT),
        flex_shrink: 0.0,
        ..default()
    }))
    .with_children(|window| {
        window.spawn(strip(color));
        window
            .spawn((
                Node {
                    padding: UiRect::axes(px(10), px(6)),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    flex_shrink: 0.0,
                    ..default()
                },
                Surface::Ribbon,
            ))
            .with_children(|header| {
                let name = match page.name.as_str() {
                    // Who plays alone has no name.
                    "" => "Personaggio",
                    name => name,
                };
                header.spawn(label(atlas, name, 28.0, GOLD));
                if let Some(socket) = socket {
                    header.spawn(label(atlas, socket.text(), 21.0, socket.color()));
                }
                text_button(header, atlas, "X", SLOT).observe(
                    |_: On<PointerClick>, mut window: ResMut<InspectWindow>| {
                        window.0 = None;
                    },
                );
            });
        guild_button(window, atlas, page);
        window
            .spawn((
                Node {
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    border_radius: ROUND,
                    ..default()
                },
                BackgroundColor(INK),
                Pickable::IGNORE,
            ))
            .with_children(|room| {
                let mut side = |slots: &[Slot]| {
                    room.spawn((column(COLUMN), Pickable::IGNORE))
                        .with_children(|pieces| {
                            for &slot in slots {
                                spawn_piece(pieces, atlas, page, slot);
                            }
                        });
                };
                side(&[Slot::Helmet, Slot::Armor, Slot::Shoes]);
                side(&[Slot::Weapon, Slot::Mount, Slot::Tool]);
                let weapon = piece(&page.worn, Slot::Weapon).map(item_of);
                spawn_person(room, atlas, hero_of(weapon));
            });
        window.spawn((
            label(
                atlas,
                "Clic su un oggetto: la sua scheda",
                18.0,
                MUTED.lighter(0.15),
            ),
            TextLayout::justify(Justify::Center),
        ));
    });
}

fn guild_button(window: &mut ChildSpawnerCommands, atlas: &Atlas, page: &PersonPage) {
    if let Some(guild) = &page.guild {
        text_button(window, atlas, &guild.name, SLOT)
            .with_children(|button| {
                button.spawn(super::super::look_picker::picture(
                    atlas,
                    guild.emblem,
                    20.0,
                ));
            })
            .observe(|_: On<PointerClick>, mut shown: ResMut<ShownPiece>| shown.1 = true);
    }
}

fn spawn_person(room: &mut ChildSpawnerCommands, atlas: &Atlas, hero: Hero) {
    let body = portraits::body(hero);
    let size = body.size();
    room.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            right: px(0),
            top: px(0),
            bottom: px(0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        // The pieces are over it.
        ZIndex(-1),
        Pickable::IGNORE,
    ))
    .with_child((
        Node {
            height: percent(100),
            aspect_ratio: Some(size.x / size.y),
            flex_shrink: 0.0,
            ..default()
        },
        atlas.picture(Sheet::Portraits, body),
        Pickable::IGNORE,
    ));
}

fn spawn_piece(parent: &mut ChildSpawnerCommands, atlas: &Atlas, page: &PersonPage, slot: Slot) {
    let item = piece(&page.worn, slot).map(item_of);
    // Few people carry a tool: its empty place would say nothing.
    if item.is_none() && slot == Slot::Tool {
        return;
    }
    let size = if slot == Slot::Weapon { WEAPON } else { PIECE };
    parent
        .spawn((
            Node {
                width: px(COLUMN),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(4),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|place| {
            let border = if item.is_some() && page.card == Some(slot) {
                Color::WHITE
            } else {
                EDGE
            };
            let mut square = place.spawn((
                Surface::Trim,
                Node {
                    width: px(size),
                    height: px(size),
                    border: px(3).all(),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BorderColor::all(border),
            ));
            button(&mut square, SLOT);
            let Some(item) = item else {
                place.spawn(label(atlas, slot.name(), 18.0, MUTED));
                return;
            };
            fill_square(&mut square, atlas, item, size);
            square.observe(move |_: On<PointerClick>, mut card: ResMut<ShownPiece>| {
                card.0 = Some(slot).filter(|slot| card.0 != Some(*slot));
            });
            let color = if item.has_rarity() {
                rarity_color(item.rarity)
            } else {
                TEXT
            };
            place.spawn((
                label(atlas, item.def().name, 18.0, color),
                TextLayout::justify(Justify::Center),
            ));
        });
}

fn fill_square(square: &mut EntityCommands, atlas: &Atlas, item: Item, size: f32) {
    let icon = size - 14.0;
    square.with_child((
        Node {
            width: px(icon),
            height: px(icon),
            ..default()
        },
        atlas.picture(Sheet::Icons, item_icon(item.id)),
        Pickable::IGNORE,
    ));
    if item.has_rarity() {
        rarity_frame(square, item.rarity);
    }
    if let Some(tier) = item.def().tier {
        square.with_child((
            Node {
                position_type: PositionType::Absolute,
                right: px(0),
                bottom: px(0),
                padding: UiRect::horizontal(px(5)),
                border_radius: INNER,
                ..default()
            },
            BackgroundColor(INK),
            Pickable::IGNORE,
            children![label(
                atlas,
                tier.to_string(),
                18.0,
                item_card::tier_color(tier)
            )],
        ));
    }
    if let Some(rune) = item.rune {
        square.with_children(|square| {
            square
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(-24),
                        top: px(-24),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_child(rune_picture(atlas, rune, item.rune_broken, 48.0));
        });
    }
}

fn spawn_spells(
    row: &mut ChildSpawnerCommands,
    atlas: &Atlas,
    worn: &[WornPiece],
    weapon: Option<Item>,
) {
    let rune = weapon.and_then(|weapon| weapon.active_rune());
    let spells: Vec<(SpellKey, SpellId)> = SpellKey::ALL
        .into_iter()
        .filter_map(|key| {
            let (slot, group) = key.source();
            Some((key, item_of(piece(worn, slot)?).spell(group)?))
        })
        .collect();
    row.spawn(panel(Node {
        width: px(SPELLS_WIDTH),
        height: px(HEIGHT),
        flex_shrink: 0.0,
        row_gap: px(5),
        ..default()
    }))
    .with_children(|window| {
        if let Some(weapon) = weapon {
            spawn_weapon(window, atlas, weapon);
        }
        // Those of the weapon on the left and those of the clothes on the right,
        // so there is room for the longest words under them.
        window
            .spawn((
                Node {
                    column_gap: px(6),
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|columns| {
                for is_weapon in [true, false] {
                    columns
                        .spawn((
                            Node {
                                flex_direction: FlexDirection::Column,
                                flex_grow: 1.0,
                                flex_basis: px(0),
                                row_gap: px(5),
                                ..default()
                            },
                            Pickable::IGNORE,
                        ))
                        .with_children(|column| {
                            for &(key, spell) in &spells {
                                if (key.source().0 == Slot::Weapon) == is_weapon {
                                    spawn_spell(column, atlas, key, spell, rune);
                                }
                            }
                        });
                }
            });
        let Some(&(_, first)) = spells.first() else {
            window.spawn(label(atlas, "Nessuna spell", 21.0, MUTED));
            return;
        };
        let def = first.runic_def(rune);
        window.spawn((SpellTitle, label(atlas, def.name, 21.0, GOLD)));
        window.spawn((SpellText, label(atlas, def.describe(), 17.0, TEXT)));
    });
}

/// The first thing one reads: the weapon, its rune and what the rune is for.
fn spawn_weapon(window: &mut ChildSpawnerCommands, atlas: &Atlas, weapon: Item) {
    let def = weapon.def();
    window
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: px(14),
                padding: px(4).all(),
                flex_shrink: 0.0,
                border_radius: ROUND,
                ..default()
            },
            BackgroundColor(INK),
            Pickable::IGNORE,
        ))
        .with_children(|row| {
            let socket = Socket::of(weapon);
            match socket {
                Some(socket) => on_seal(row, atlas, weapon.id, socket, SEAL),
                None => {
                    row.spawn((
                        Node {
                            width: px(72),
                            height: px(72),
                            flex_shrink: 0.0,
                            ..default()
                        },
                        atlas.picture(Sheet::Icons, item_icon(weapon.id)),
                        Pickable::IGNORE,
                    ));
                }
            }
            row.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|words| {
                match socket {
                    Some(socket) => {
                        let color = socket.color();
                        if let Some(rune) = socket.active() {
                            words.spawn(label(atlas, rune_name(rune), 36.0, color));
                            words.spawn(label(atlas, rune_role(rune), 22.0, color));
                        } else {
                            words.spawn(label(atlas, socket.text(), 28.0, color));
                        }
                    }
                    None => {
                        words.spawn(label(atlas, def.name, 28.0, GOLD));
                    }
                }
                let tier = def.tier.map(|tier| format!("tier {tier}"));
                let line = match (socket, tier) {
                    (Some(_), Some(tier)) => format!("{}, {tier}", def.name),
                    (Some(_), None) => def.name.to_owned(),
                    (None, tier) => tier.unwrap_or_default(),
                };
                words
                    .spawn((
                        Node {
                            column_gap: px(12),
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .with_children(|state| {
                        state.spawn(label(atlas, line, 20.0, TEXT));
                        if weapon.has_rarity() {
                            let color = rarity_color(weapon.rarity);
                            state.spawn(label(atlas, weapon.rarity.name(), 20.0, color));
                        }
                    });
            });
        });
}

/// The spells of the weapon have the border and the picture of the rune, which
/// changes them. Those of the armour do not.
fn spawn_spell(
    window: &mut ChildSpawnerCommands,
    atlas: &Atlas,
    key: SpellKey,
    spell: SpellId,
    rune: Option<Rune>,
) {
    let mark = rune_on(spell, rune);
    let border = mark.map_or(EDGE, crate::render::atlas::rune_color);
    let mut line = window.spawn((
        Node {
            height: px(42),
            flex_shrink: 0.0,
            align_items: AlignItems::Center,
            column_gap: px(8),
            padding: UiRect::horizontal(px(6)),
            border: px(2).all(),
            ..default()
        },
        BorderColor::all(border),
    ));
    button(&mut line, INK);
    line.with_children(|line| {
        line.spawn((
            Node {
                width: px(34),
                height: px(34),
                flex_shrink: 0.0,
                border_radius: INNER,
                ..default()
            },
            atlas.picture(Sheet::Icons, spell_icon(spell)),
            Pickable::IGNORE,
        ));
        line.spawn((
            Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                ..default()
            },
            label(atlas, spell.runic_def(rune).name, 20.0, TEXT),
        ));
        if let Some(rune) = mark {
            line.spawn(rune_picture(atlas, rune, false, 24.0));
        }
        line.spawn((
            KeyText::of(Action::Spell(key)),
            label(atlas, key.label(), 24.0, GOLD),
        ));
    })
    .observe(
        move |_: On<PointerOver>,
              mut title: Single<&mut Text, With<SpellTitle>>,
              mut text: Single<&mut Text, (With<SpellText>, Without<SpellTitle>)>| {
            let def = spell.runic_def(rune);
            title.0 = def.name.to_owned();
            text.0 = def.describe();
        },
    );
}
