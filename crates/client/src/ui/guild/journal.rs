//! The log: who did what, the newest first. It can be thousands of lines long,
//! so only those on the screen exist, and older ones are asked at the bottom.

use bevy::prelude::*;

use super::{
    Act, Filter, GuildWindow, List, Page, Painter, on_click,
    parts::{self, row, small},
    when,
};
use crate::{
    guilds::{GuildCommand, LogEvent, LogLine, OwnGuild, Permission},
    items::catalog::ItemId,
    render::atlas::Atlas,
    ui::{
        SLOT, TEXT, look_picker, scroll,
        style::{PaperText, Surface, paper_muted, paper_text},
    },
};

/// Height of a line, enough for two rows of words, and of the title of a day.
const LINE: f32 = 42.0;
const TITLE: f32 = 24.0;
/// Pixels built beyond what is seen, and before the end at which to ask more.
const BEYOND: f32 = 120.0;

/// The list of the log, filled apart from the rest of the window.
#[derive(Component, Default)]
pub struct LogList {
    /// The first and last built, how many there are and the newest number.
    built: Option<(usize, usize, usize, u64)>,
}

/// A line of the log on the screen, with its number.
#[derive(Component, Clone, Copy)]
pub struct LogRow(pub u64);

pub(super) fn draw(
    painter: &Painter,
    parent: &mut ChildSpawnerCommands,
    place_of: &impl Fn(List) -> ScrollPosition,
) {
    let filter = painter.shown.chosen.filter;
    parent
        .spawn((row(6.0), Pickable::IGNORE))
        .with_children(|line| {
            for (which, name) in [
                (Filter::All, "Tutto"),
                (Filter::People, "Persone"),
                (Filter::Chest, "Cassa"),
            ] {
                let mut button = small(painter, line, name, SLOT);
                if which == filter {
                    button.insert(Surface::Ribbon);
                }
                button.observe(on_click(Act::Filter(which)));
            }
            parts::gap(line);
            line.spawn(paper_muted(painter.atlas, "ultimi 30 giorni", 18.0));
        });
    let kind = List::Log(filter);
    parent
        .spawn((
            kind,
            LogList::default(),
            place_of(kind),
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                min_height: px(0),
                overflow: Overflow::scroll_y(),
                ..default()
            },
        ))
        .observe(scroll);
}

/// One thing of the list: the title of a day, or a line.
enum Entry<'a> {
    Day(String),
    Line(&'a LogLine),
    Nothing(&'static str),
}

impl Entry<'_> {
    fn height(&self) -> f32 {
        match self {
            Self::Day(_) => TITLE,
            Self::Line(_) | Self::Nothing(_) => LINE,
        }
    }
}

fn entries(log: &[LogLine], filter: Filter, is_whole: bool, now: u64) -> Vec<Entry<'_>> {
    let mut entries: Vec<Entry> = Vec::new();
    let mut last = None;
    let wanted = log.iter().filter(|line| match filter {
        Filter::All => true,
        Filter::People => !line.what.is_about_tabs(),
        Filter::Chest => line.what.is_about_tabs(),
    });
    for line in wanted {
        let day = when::day(line.at, now);
        if last.as_ref() != Some(&day) {
            entries.push(Entry::Day(day.clone()));
            last = Some(day);
        }
        entries.push(Entry::Line(line));
    }
    if entries.is_empty() {
        entries.push(Entry::Nothing(if is_whole {
            "Non c'è niente da leggere."
        } else {
            "Sto leggendo il registro..."
        }));
    }
    entries
}

/// Builds the lines that are on the screen, and asks for the older ones.
pub(super) fn fill(
    mut commands: Commands,
    atlas: Res<Atlas>,
    window: Res<GuildWindow>,
    own: Res<OwnGuild>,
    list: Query<(Entity, &mut LogList, &ScrollPosition, &ComputedNode)>,
    mut requests: MessageWriter<GuildCommand>,
    mut asked: Local<Option<Option<u64>>>,
) {
    let is_reading = window.is_open
        && window.chosen.page == Page::Log
        && own
            .view
            .as_ref()
            .is_some_and(|view| view.has(Permission::ReadLog));
    if !is_reading {
        *asked = None;
        return;
    }
    // Every time the page is opened the newest lines are read again.
    if asked.is_none() {
        *asked = Some(None);
        requests.write(GuildCommand::ReadLog { before: None });
    }
    let mut list = list;
    let Ok((entity, mut built, position, computed)) = list.single_mut() else {
        return;
    };
    let entries = entries(&own.log, window.chosen.filter, own.log_is_whole, when::now());
    let height = computed.size().y * computed.inverse_scale_factor();
    // Before the first layout, more than any window is tall.
    let height = if height > 0.0 { height } else { 600.0 };
    let (from, to) = (position.0.y - BEYOND, position.0.y + height + BEYOND);
    let (mut first, mut end, mut before, mut after) = (entries.len(), 0, 0.0, 0.0);
    let mut top = 0.0;
    for (index, entry) in entries.iter().enumerate() {
        let bottom = top + entry.height();
        if bottom < from {
            before = bottom;
        } else if top > to {
            after += entry.height();
        } else {
            first = first.min(index);
            end = index + 1;
        }
        top = bottom;
    }

    let oldest = own.log.last().map(|line| line.number);
    if !own.log_is_whole
        && oldest.is_some()
        && position.0.y + height + BEYOND >= top
        && *asked != Some(oldest)
    {
        *asked = Some(oldest);
        requests.write(GuildCommand::ReadLog { before: oldest });
    }

    let newest = own.log.first().map_or(0, |line| line.number);
    let wanted = (first, end, entries.len(), newest);
    if built.built == Some(wanted) {
        return;
    }
    built.built = Some(wanted);
    commands
        .entity(entity)
        .despawn_children()
        .with_children(|list| {
            spacer(list, before);
            for entry in entries.get(first..end).unwrap_or_default() {
                draw_entry(&atlas, list, &own, entry);
            }
            spacer(list, after);
        });
}

fn spacer(list: &mut ChildSpawnerCommands, height: f32) {
    list.spawn((
        Node {
            height: px(height),
            flex_shrink: 0.0,
            ..default()
        },
        Pickable::IGNORE,
    ));
}

fn draw_entry(atlas: &Atlas, list: &mut ChildSpawnerCommands, own: &OwnGuild, entry: &Entry) {
    let node = |height| Node {
        height: px(height),
        flex_shrink: 0.0,
        overflow: Overflow::clip(),
        align_items: AlignItems::Center,
        column_gap: px(8),
        ..default()
    };
    match entry {
        Entry::Day(day) => {
            let painter = |list: &mut ChildSpawnerCommands| {
                list.spawn((
                    paper_muted(atlas, day.clone(), 18.0),
                    TextLayout::no_wrap(),
                ));
                list.spawn((
                    Node {
                        height: px(2),
                        ..parts::grow()
                    },
                    BackgroundColor(Color::srgba(0.55, 0.40, 0.24, 0.4)),
                    Pickable::IGNORE,
                ));
            };
            list.spawn((node(TITLE), Pickable::IGNORE))
                .with_children(painter);
        }
        Entry::Nothing(text) => {
            list.spawn((node(LINE), Pickable::IGNORE))
                .with_child(paper_muted(atlas, *text, 20.0));
        }
        Entry::Line(line) => {
            let emblem = own
                .view
                .as_ref()
                .map_or(ItemId::RunicSabre, |view| view.emblem);
            list.spawn((LogRow(line.number), node(LINE), Pickable::IGNORE))
                .with_children(|row| {
                    row.spawn((
                        Node {
                            width: px(30),
                            height: px(30),
                            border: px(2).all(),
                            flex_shrink: 0.0,
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        BackgroundColor(SLOT),
                        BorderColor::all(crate::ui::EDGE),
                        Pickable::IGNORE,
                    ))
                    .with_child(look_picker::picture(
                        atlas,
                        icon_of(&line.what, emblem),
                        24.0,
                    ));
                    row.spawn((parts::grow(), Pickable::IGNORE))
                        .with_children(|words| {
                            words
                                .spawn(paper_text(atlas, line.who.clone(), 20.0))
                                .with_child((
                                    PaperText,
                                    TextSpan::new(format!(" {}", line.what.text())),
                                    atlas.interface_font(18.0),
                                    TextColor(TEXT),
                                ));
                        });
                    row.spawn((
                        paper_muted(atlas, when::clock(line.at), 18.0),
                        TextLayout::no_wrap(),
                    ));
                });
        }
    }
}

/// The item that says at a glance what a line is about.
fn icon_of(what: &LogEvent, emblem: ItemId) -> ItemId {
    match what {
        LogEvent::Put { item, .. } | LogEvent::Took { item, .. } => *item,
        LogEvent::TabBought { .. }
        | LogEvent::GoldTransferred { .. }
        | LogEvent::TabEdited { .. }
        | LogEvent::AccessChanged { .. } => ItemId::LightWood,
        LogEvent::Joined { .. } | LogEvent::Left | LogEvent::Expelled { .. } => {
            ItemId::LeatherJacket
        }
        LogEvent::RoleChanged { .. }
        | LogEvent::CommandGiven { .. }
        | LogEvent::RoleAdded { .. }
        | LogEvent::RoleEdited { .. }
        | LogEvent::RoleRemoved { .. }
        | LogEvent::MessageChanged => ItemId::FieldBanner,
        LogEvent::Created | LogEvent::LookChanged => emblem,
    }
}
