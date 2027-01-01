//! The three characters whose effects and shields we can inspect. Ours are large,
//! beside our own badge; those of the others are small, under their bars.

use bevy::{
    ecs::system::SystemParam, picking::hover::Hovered, prelude::*, ui::UiGlobalTransform,
    window::PrimaryWindow,
};

use super::{
    GOLD, GREEN, INK, RED, TEXT, label, panel, set_text, shown,
    style::{INNER, clock, set_sweep},
    weight::Load,
};
use crate::{
    actors::dragon::Dragon,
    battle::Team,
    combat::{
        crowd::Focused,
        damage::{Health, Shielded},
        definition::Control,
        spells::StatusId,
        status::{ActiveStatus, Statuses, id_of},
    },
    config::{CONTROL_MEMORY, FOCUS_TIME},
    dungeons::Boss,
    items::{catalog::ItemId, inventory::Inventory},
    mounts::Riding,
    online::LocalPlayer,
    render::{
        DrawSet,
        atlas::{Atlas, Frame, Sheet, item_icon, status_icon},
        dungeons::Unseen,
        frames,
    },
    selection::Selection,
    state::AppState,
};

/// Side of a small icon, with its border.
const SIDE: f32 = 22.0;
/// Side of one of ours, with its border.
const LARGE: f32 = 40.0;
/// Between two of ours.
const GAP: f32 = 4.0;
/// Under one of ours, for the time that it has left.
const TIME_SPACE: f32 = 17.0;
/// Most of ours in a line, and fewest that are worth a place left of what is in
/// the middle of the screen.
const MOST: u16 = 8;
const FEWEST: u16 = 3;
/// Room for the buttons of the top right corner.
const CORNER: f32 = 230.0;
/// Our icons start here, and what begins lower than `BLOCK_BOTTOM` is not in
/// their way.
const BLOCK_TOP: f32 = 6.0;
const BLOCK_BOTTOM: f32 = 130.0;
const TOOLTIP: Vec2 = Vec2::new(340.0, 270.0);
const FIXED: Color = Color::srgb_u8(190, 178, 160);

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Subject {
    Player,
    Selected,
    /// The boss of a dungeon while it fights, or else the dragon.
    Boss,
}

/// The badge of a character: our icons go to the right of those on show.
#[derive(Component)]
pub(super) struct BadgeFrame(pub Subject);

/// What is shown at the top in the middle of the screen: our icons keep off it.
#[derive(Component)]
pub(super) struct TopCentre;

#[derive(SystemParam)]
pub(super) struct Subjects<'w, 's> {
    me: Query<'w, 's, Entity, With<LocalPlayer>>,
    dragon: Query<'w, 's, Entity, With<Dragon>>,
    bosses: Query<'w, 's, Entity, (With<Boss>, Without<Shielded>, Without<Unseen>)>,
    selection: Res<'w, Selection>,
}

impl Subjects<'_, '_> {
    pub(super) fn entity(&self, subject: Subject) -> Option<Entity> {
        match subject {
            Subject::Player => self.me.single().ok(),
            Subject::Selected => self.selection.0,
            Subject::Boss => self.bosses.iter().chain(&self.dragon).next(),
        }
    }
}

#[derive(Component)]
struct Shield(Subject);

pub(super) fn shield(subject: Subject) -> impl Bundle {
    (
        Shield(subject),
        Node {
            position_type: PositionType::Absolute,
            width: px(0),
            height: percent(100),
            // Inside the points of the bar.
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BackgroundColor(Color::WHITE),
        // Darker down there, or the white numbers over it could not be read.
        BackgroundGradient(vec![
            LinearGradient::to_bottom(vec![
                ColorStop::percent(Color::srgb_u8(232, 240, 250), 0.0),
                ColorStop::percent(Color::srgb_u8(168, 180, 198), 26.0),
                ColorStop::percent(Color::srgb_u8(104, 116, 136), 100.0),
            ])
            .into(),
        ]),
        Pickable::IGNORE,
    )
}

fn update_shields(
    subjects: Subjects,
    characters: Query<(&Health, &Statuses)>,
    mut shields: Query<(&Shield, &mut Node)>,
) {
    for (shield, mut node) in &mut shields {
        let character = subjects
            .entity(shield.0)
            .and_then(|id| characters.get(id).ok());
        let (left, width) = character.map_or((0.0, 0.0), |(health, statuses)| {
            let width = (statuses.shield() / health.max.max(1.0)).clamp(0.0, 1.0);
            // At full health the white part lies over the end of the bar.
            (health.fraction().min(1.0 - width), width)
        });
        if node.width != percent(width * 100.0) || node.left != percent(left * 100.0) {
            node.width = percent(width * 100.0);
            node.left = percent(left * 100.0);
        }
    }
}

#[derive(Component)]
struct Row {
    subject: Subject,
    /// Only the bad effects or only the good ones, or both.
    only_bad: Option<bool>,
    icons: Vec<Icon>,
}

/// Where our two lines of icons are.
#[derive(Component)]
struct OwnBlock;

#[derive(Component)]
struct Details;

/// The words of the tooltip: the name, what it does, and what is left of it.
#[derive(Component, Clone, Copy)]
enum DetailsLine {
    Name,
    What,
    Left,
}

/// The line of small icons of the selected character or of the boss.
pub(super) fn row(subject: Subject) -> impl Bundle {
    let place = if subject == Subject::Boss {
        Node::default()
    } else {
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            top: percent(100),
            margin: px(3).top(),
            ..default()
        }
    };
    (
        Row {
            subject,
            only_bad: None,
            icons: Vec::new(),
        },
        Node {
            display: Display::Grid,
            grid_template_columns: RepeatedGridTrack::px(MOST, SIDE),
            row_gap: px(2),
            column_gap: px(1),
            ..place
        },
        Pickable::IGNORE,
    )
}

/// Our good effects, and under them the bad ones.
fn spawn_own_rows(mut commands: Commands) {
    commands
        .spawn((
            OwnBlock,
            Node {
                position_type: PositionType::Absolute,
                top: px(BLOCK_TOP),
                flex_direction: FlexDirection::Column,
                row_gap: px(GAP),
                ..default()
            },
            Pickable::IGNORE,
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|block| {
            for only_bad in [false, true] {
                block.spawn((
                    Row {
                        subject: Subject::Player,
                        only_bad: Some(only_bad),
                        icons: Vec::new(),
                    },
                    Node {
                        display: Display::Grid,
                        grid_template_columns: RepeatedGridTrack::px(MOST, LARGE),
                        row_gap: px(GAP),
                        column_gap: px(GAP),
                        ..default()
                    },
                    Pickable::IGNORE,
                ));
            }
        });
}

/// Left edge of our icons and how many go in a line, on a screen this wide, with
/// the badges ending at `badges` and `centre` taken in the middle. Right of the
/// badges, and past what is in the middle when there is no room before it.
fn block_place(screen: f32, badges: f32, centre: Option<(f32, f32)>) -> (f32, u16) {
    let fit = |from: f32, to: f32| {
        let count = ((to - from + GAP) / (LARGE + GAP)).floor().max(0.0);
        (count as u16).min(MOST)
    };
    let left = badges + 2.0 * GAP;
    let Some((start, end)) = centre else {
        return (left, fit(left, screen - CORNER).max(1));
    };
    let before = fit(left, start - 2.0 * GAP);
    if before >= FEWEST {
        return (left, before);
    }
    let left = left.max(end + 2.0 * GAP);
    (left, fit(left, screen - CORNER).max(1))
}

/// Where a node is, in the pixels of the interface.
fn area(node: &ComputedNode, place: &UiGlobalTransform) -> Rect {
    let scale = node.inverse_scale_factor();
    Rect::from_center_size(place.translation * scale, node.size() * scale)
}

fn place_own_rows(
    screen: Single<&Window, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    badges: Query<(
        &BadgeFrame,
        &ComputedNode,
        &UiGlobalTransform,
        &InheritedVisibility,
    )>,
    centre: Query<(&ComputedNode, &UiGlobalTransform, &InheritedVisibility), With<TopCentre>>,
    mut block: Single<&mut Node, With<OwnBlock>>,
    mut rows: Query<(&Row, &mut Node), Without<OwnBlock>>,
) {
    let end = badges
        .iter()
        // Ours keeps its place even while it is hidden.
        .filter(|(badge, _, _, visible)| badge.0 == Subject::Player || visible.get())
        .map(|(_, node, place, _)| area(node, place).max.x)
        .fold(0.0, f32::max);
    let taken = centre
        .iter()
        .filter(|(node, _, visible)| visible.get() && !node.is_empty())
        .map(|(node, place, _)| area(node, place))
        .filter(|area| area.min.y < BLOCK_BOTTOM)
        .reduce(|a, b| a.union(b))
        .map(|area| (area.min.x, area.max.x));
    let (left, count) = block_place(screen.width() / scale.0, end, taken);
    if block.left != px(left) {
        block.left = px(left);
    }
    for (row, mut node) in &mut rows {
        if row.only_bad.is_none() {
            continue;
        }
        let columns: Vec<RepeatedGridTrack> = RepeatedGridTrack::px(count, LARGE);
        if node.grid_template_columns != columns {
            node.grid_template_columns = columns;
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Icon {
    Status(StatusId),
    Focus,
    Resistance(Control),
    /// Carrying more than one can without slowing down.
    Burden,
}

impl Icon {
    fn frame(self) -> &'static Frame {
        match self {
            // A stone: what weighs.
            Self::Burden => item_icon(ItemId::Granite),
            Self::Status(id) => status_icon(id),
            Self::Focus => &frames::FOCUS_ICON[0][0],
            Self::Resistance(control) => {
                let index = match control {
                    Control::Stun => 0,
                    Control::Root => 1,
                    Control::Silence => 2,
                    Control::Shove => 3,
                    Control::Slow | Control::Taunt => unreachable!("not counted"),
                };
                &frames::RESIST_ICON[0][index]
            }
        }
    }

    fn border(self) -> Color {
        match self {
            Self::Status(id) if !id.def().cleansable => FIXED,
            Self::Status(id) if id.def().is_debuff => RED.lighter(0.12),
            Self::Status(_) => GREEN.lighter(0.12),
            Self::Burden => RED.lighter(0.12),
            _ => FIXED,
        }
    }
}

#[derive(Clone, Copy)]
enum Effect<'a> {
    Status(StatusId, &'a ActiveStatus),
    Focus(Focused),
    Resistance(Control, f32, f32),
    Burden(Load),
}

/// What the tooltip says about an effect.
struct Told {
    name: String,
    what: String,
    left: String,
}

impl Effect<'_> {
    fn icon(self) -> Icon {
        match self {
            Self::Burden(_) => Icon::Burden,
            Self::Status(id, _) => Icon::Status(id),
            Self::Focus(_) => Icon::Focus,
            Self::Resistance(control, ..) => Icon::Resistance(control),
        }
    }

    fn is_bad(self) -> bool {
        match self {
            Self::Status(_, status) => status.def.is_debuff,
            Self::Burden(_) => true,
            Self::Focus(_) | Self::Resistance(..) => false,
        }
    }

    fn level(self) -> u8 {
        match self {
            Self::Status(_, status) => status.level(),
            Self::Focus(focus) => focus.0,
            Self::Resistance(_, 0.0, _) => 3,
            Self::Resistance(_, share, _) if share < 0.5 => 2,
            Self::Resistance(..) => 1,
            Self::Burden(_) => 1,
        }
    }

    /// Which part of its time is left: the dark slice over the picture.
    fn share(self) -> f32 {
        match self {
            Self::Status(_, status) => status.remaining / status.duration,
            Self::Resistance(_, _, left) => left / CONTROL_MEMORY,
            // Only the count, not the individual clocks, travels online.
            // It lasts until something is put down.
            Self::Focus(_) | Self::Burden(_) => 0.0,
        }
    }

    /// The time written under one of ours, for what has one.
    fn time(self) -> String {
        match self {
            Self::Status(_, status) => short_time(status.remaining),
            Self::Resistance(_, _, left) => short_time(left),
            Self::Focus(_) | Self::Burden(_) => String::new(),
        }
    }

    fn details(self) -> Told {
        let level = self.level();
        let (name, what, left, removal) = match self {
            Self::Status(_, status) => {
                let removal = match (status.def.cleansable, status.def.is_debuff) {
                    (false, _) => "",
                    (true, true) => "\nSi può purificare",
                    (true, false) => "\nSi può togliere",
                };
                (
                    status.def.name.to_owned(),
                    status.describe(),
                    status.remaining,
                    removal,
                )
            }
            Self::Focus(focus) => {
                let avoided = focus.avoided() * 100.0;
                return Told {
                    name: "Focus Fire".to_owned(),
                    what: format!(
                        "Danni subiti -{avoided:.0}%\nAvversari negli ultimi {FOCUS_TIME} s: {level}"
                    ),
                    left: "Non si può togliere".to_owned(),
                };
            }
            Self::Burden(load) => {
                let way_out = if load.is_riding {
                    "Lascia qualcosa nel Deposito"
                } else {
                    "Lascia qualcosa o sali su un animale"
                };
                return Told {
                    name: "Troppo peso".to_owned(),
                    what: format!("Porti {}\nVelocità -{}%", load.text(), load.lost()),
                    left: way_out.to_owned(),
                };
            }
            Self::Resistance(control, share, left) => (
                format!("Resistenza: {}", control.name()),
                if share == 0.0 {
                    "Immunità".to_owned()
                } else {
                    format!("Durata del prossimo effetto -{:.0}%", (1.0 - share) * 100.0)
                },
                left,
                "\nNon si può togliere",
            ),
        };
        let left = time_text(left);
        Told {
            name,
            what,
            left: format!("Ancora {left}   Livello {level}{removal}"),
        }
    }
}

/// "4,2 s", or "59 min" for what lasts long.
pub(super) fn time_text(seconds: f32) -> String {
    if seconds >= 60.0 {
        format!("{:.0} min", (seconds / 60.0).ceil())
    } else {
        format!("{seconds:.1} s").replace('.', ",")
    }
}

/// "45 s", or "20 min": whole numbers, to fit under an icon.
fn short_time(seconds: f32) -> String {
    let seconds = seconds.ceil();
    if seconds >= 60.0 {
        format!("{:.0} min", (seconds / 60.0).ceil())
    } else {
        format!("{seconds:.0} s")
    }
}

fn effects(statuses: &Statuses, focus: Option<Focused>) -> impl Iterator<Item = Effect<'_>> {
    let active = [true, false].into_iter().flat_map(move |debuff| {
        statuses
            .iter()
            .filter(move |s| s.def.is_debuff == debuff)
            .filter_map(|s| Some(Effect::Status(id_of(s.def)?, s)))
    });
    let focus = focus
        .filter(|focus| focus.avoided() > 0.0)
        .map(Effect::Focus);
    let resistance = statuses
        .resistance()
        .iter()
        .map(|(control, share, left)| Effect::Resistance(control, share, left));
    active.chain(focus).chain(resistance)
}

/// The parts of an icon are its clock, its level and, on ours, its time.
fn spawn_icon(row: &mut ChildSpawnerCommands, atlas: &Atlas, effect: Effect, is_own: bool) {
    let icon = effect.icon();
    let side = if is_own { LARGE } else { SIDE };
    // In our lines the colour says on which side of us it is.
    let border = match (is_own, effect.is_bad()) {
        (false, _) => icon.border(),
        (true, true) => RED.lighter(0.12),
        (true, false) => GREEN.lighter(0.12),
    };
    row.spawn((
        Node {
            width: px(side),
            height: px(side),
            border: px(2).all(),
            border_radius: BorderRadius::MAX,
            margin: if is_own {
                px(TIME_SPACE).bottom()
            } else {
                UiRect::default()
            },
            ..default()
        },
        Hovered::default(),
        BorderColor::all(border),
        BackgroundColor(INK),
        atlas.picture(Sheet::Icons, icon.frame()),
    ))
    .with_children(|icon| {
        // It closes from the first update on.
        icon.spawn(clock(BorderRadius::MAX));
        let level = effect.level();
        let label_text = if level > 1 {
            level.to_string()
        } else {
            String::new()
        };
        if !is_own {
            icon.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    bottom: px(-3),
                    right: px(0),
                    ..default()
                },
                label(atlas, label_text, 18.0, Color::WHITE),
            ));
            return;
        }
        icon.spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px(-7),
                right: px(-7),
                border_radius: INNER,
                ..default()
            },
            // Without a level it has no width.
            BackgroundColor(INK),
            label(atlas, label_text, 21.0, GOLD),
        ));
        icon.spawn((
            Node {
                position_type: PositionType::Absolute,
                top: percent(100),
                left: px(-6),
                right: px(-6),
                margin: px(2).top(),
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_child((
            Node {
                padding: px(4).horizontal(),
                border_radius: INNER,
                ..default()
            },
            label(atlas, effect.time(), 18.0, TEXT),
            TextLayout::no_wrap(),
            BackgroundColor(INK.with_alpha(0.85)),
        ));
    });
}

fn update(
    mut commands: Commands,
    atlas: Res<Atlas>,
    subjects: Subjects,
    characters: Query<(&Statuses, Option<&Focused>)>,
    mut rows: Query<(Entity, &mut Row, Option<&Children>)>,
    icons: Query<(&Hovered, &Children)>,
    wrappers: Query<&Children>,
    mut clocks: Query<&mut BackgroundGradient>,
    mut texts: Query<&mut Text, Without<DetailsLine>>,
    details: Single<(&mut Node, &mut Visibility), With<Details>>,
    mut lines: Query<(&DetailsLine, &mut Text)>,
    screen: Single<&Window, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    // Nothing is carried on the island of the battles.
    carrier: Query<(&Inventory, Option<&Riding>), (With<LocalPlayer>, Without<Team>)>,
) {
    let load = carrier
        .single()
        .ok()
        .map(|(inventory, riding)| Load::of(inventory, riding))
        .filter(|load| load.is_over());
    let mut tooltip = None;
    for (entity, mut row, children) in &mut rows {
        let character = subjects
            .entity(row.subject)
            .and_then(|id| characters.get(id).ok());
        // Only our own weight is known.
        let burden = load.filter(|_| row.subject == Subject::Player);
        let only_bad = row.only_bad;
        let is_own = row.subject == Subject::Player;
        let current = || {
            let effects = character
                .into_iter()
                .flat_map(|(statuses, focus)| effects(statuses, focus.copied()));
            burden
                .map(Effect::Burden)
                .into_iter()
                .chain(effects)
                .filter(move |effect| only_bad.is_none_or(|bad| effect.is_bad() == bad))
        };
        if !row.icons.iter().copied().eq(current().map(Effect::icon)) {
            row.icons = current().map(Effect::icon).collect();
            let mut list = commands.entity(entity);
            list.despawn_children();
            list.with_children(|row| {
                for effect in current() {
                    spawn_icon(row, &atlas, effect, is_own);
                }
            });
        } else if let Some(children) = children {
            for (&child, effect) in children.into_iter().zip(current()) {
                let (hovered, parts) = icons.get(child).unwrap();
                set_sweep(&mut clocks.get_mut(parts[0]).unwrap(), effect.share());
                let mut text = texts.get_mut(parts[1]).unwrap();
                let level = effect.level();
                if level > 1 {
                    set_text(&mut text, level.to_string());
                } else if !text.is_empty() {
                    text.0.clear();
                }
                if is_own {
                    let time = wrappers.get(parts[2]).unwrap()[0];
                    set_text(&mut texts.get_mut(time).unwrap(), effect.time());
                }
                if hovered.get() {
                    tooltip = Some(effect.details());
                }
            }
        }
    }
    let (mut node, mut visibility) = details.into_inner();
    let is_told = tooltip.is_some();
    visibility.set_if_neq(shown(is_told));
    let told = tooltip.unwrap_or_else(|| Told {
        name: String::new(),
        what: String::new(),
        left: String::new(),
    });
    for (line, mut text) in &mut lines {
        let words = match line {
            DetailsLine::Name => &told.name,
            DetailsLine::What => &told.what,
            DetailsLine::Left => &told.left,
        };
        set_text(&mut text, words.clone());
    }
    if is_told && let Some(cursor) = screen.cursor_position() {
        let screen = screen.size() / scale.0;
        let free = screen - TOOLTIP;
        let corner = (cursor / scale.0 + 16.0).min(free).max(Vec2::ZERO);
        let height = px(screen.y.min(TOOLTIP.y));
        if node.left != px(corner.x) || node.top != px(corner.y) || node.max_height != height {
            node.left = px(corner.x);
            node.top = px(corner.y);
            node.max_height = height;
        }
    }
}

fn spawn_details(mut commands: Commands, atlas: Res<Atlas>) {
    commands.spawn((
        Details,
        panel(Node {
            position_type: PositionType::Absolute,
            width: px(TOOLTIP.x),
            max_width: percent(100),
            max_height: px(TOOLTIP.y),
            overflow: Overflow::clip(),
            ..default()
        }),
        Pickable::IGNORE,
        children![
            (DetailsLine::Name, label(&atlas, "", 24.0, GOLD)),
            (DetailsLine::What, label(&atlas, "", 18.0, TEXT)),
            (DetailsLine::Left, label(&atlas, "", 18.0, FIXED)),
        ],
        Visibility::Hidden,
        GlobalZIndex(9),
        DespawnOnExit(AppState::Playing),
    ));
}

pub(super) struct StatusesPlugin;

impl Plugin for StatusesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Playing), (spawn_details, spawn_own_rows))
            .add_systems(
                Update,
                (update, place_own_rows, update_shields)
                    .after(DrawSet::Input)
                    .run_if(in_state(AppState::Playing)),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ours_keep_off_the_middle_of_the_screen() {
        // Nothing in the middle: a whole line beside the badges.
        assert_eq!(block_place(1280.0, 396.0, None), (404.0, MOST));
        // Room before the bar of the boss for a shorter line.
        let boss = Some((420.0, 860.0));
        assert_eq!(block_place(1280.0, 201.0, boss), (209.0, 4));
        // With somebody selected there is none: past the bar.
        let (left, count) = block_place(1280.0, 396.0, boss);
        assert_eq!(left, 868.0);
        assert!(left + f32::from(count) * (LARGE + GAP) <= 1280.0 - CORNER + GAP);
    }

    #[test]
    fn short_times_are_whole() {
        assert_eq!(short_time(44.2), "45 s");
        assert_eq!(short_time(1199.5), "20 min");
    }
}
