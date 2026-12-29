//! The three characters whose effects and shields we can inspect.

use bevy::{ecs::system::SystemParam, picking::hover::Hovered, prelude::*, window::PrimaryWindow};

use super::{GREEN, INK, RED, TEXT, label, panel, set_text, shown, weight::Load};
use crate::{
    actors::dragon::Dragon,
    battle::Team,
    items::{catalog::ItemId, inventory::Inventory},
    mounts::Riding,
    combat::{
        crowd::Focused,
        damage::{Health, Shielded},
        definition::Control,
        spells::StatusId,
        status::{ActiveStatus, Statuses, id_of},
    },
    config::{CONTROL_MEMORY, FOCUS_TIME},
    dungeons::Boss,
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

const SIDE: f32 = 22.0;
const TOOLTIP: Vec2 = Vec2::new(340.0, 270.0);
const FIXED: Color = Color::srgb_u8(184, 176, 173);

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Subject {
    Player,
    Selected,
    /// The boss of a dungeon while it fights, or else the dragon.
    Boss,
}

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
            ..default()
        },
        BackgroundColor(Color::WHITE),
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
    icons: Vec<Icon>,
}

#[derive(Component)]
struct Details;

#[derive(Component)]
struct DetailsText;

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
            icons: Vec::new(),
        },
        Node {
            display: Display::Grid,
            grid_template_columns: RepeatedGridTrack::px(8, SIDE),
            row_gap: px(2),
            column_gap: px(1),
            ..place
        },
        Pickable::IGNORE,
    )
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

impl Effect<'_> {
    fn icon(self) -> Icon {
        match self {
            Self::Burden(_) => Icon::Burden,
            Self::Status(id, _) => Icon::Status(id),
            Self::Focus(_) => Icon::Focus,
            Self::Resistance(control, ..) => Icon::Resistance(control),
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

    fn shade(self) -> Val {
        let fraction = match self {
            Self::Status(_, status) => status.remaining / status.duration,
            Self::Resistance(_, _, left) => left / CONTROL_MEMORY,
            // Only the count, not the individual clocks, travels online.
            // It lasts until something is put down.
            Self::Focus(_) | Self::Burden(_) => 0.0,
        };
        px(((SIDE - 4.0) * fraction.clamp(0.0, 1.0)).ceil())
    }

    fn details(self) -> String {
        let level = self.level();
        let (name, description, left, removal) = match self {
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
                return format!(
                    "Focus Fire\nDanni subiti -{avoided:.0}%\nAvversari negli ultimi {FOCUS_TIME} s: {level}\nNon si può togliere"
                );
            }
            Self::Burden(load) => {
                let way_out = if load.is_riding {
                    "Lascia qualcosa nel Deposito"
                } else {
                    "Lascia qualcosa o sali su un animale"
                };
                return format!(
                    "Troppo peso\nPorti {}\nVelocità -{}%\n{way_out}",
                    load.text(),
                    load.lost()
                );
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
        format!("{name}\n{description}\nLivello {level}   {left}{removal}")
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

fn spawn_icon(row: &mut ChildSpawnerCommands, atlas: &Atlas, effect: Effect) {
    let icon = effect.icon();
    row.spawn((
        Node {
            width: px(SIDE),
            height: px(SIDE),
            border: px(2).all(),
            ..default()
        },
        Hovered::default(),
        BorderColor::all(icon.border()),
        BackgroundColor(INK),
        atlas.picture(Sheet::Effects, icon.frame()),
    ))
    .with_children(|icon| {
        icon.spawn((
            Node {
                position_type: PositionType::Absolute,
                bottom: px(0),
                width: percent(100),
                height: effect.shade(),
                ..default()
            },
            BackgroundColor(INK.with_alpha(0.72)),
            Pickable::IGNORE,
        ));
        let level = effect.level();
        let label_text = if level > 1 {
            level.to_string()
        } else {
            String::new()
        };
        icon.spawn((
            Node {
                position_type: PositionType::Absolute,
                bottom: px(-3),
                right: px(0),
                ..default()
            },
            label(atlas, label_text, 18.0, Color::WHITE),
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
    mut nodes: Query<&mut Node, Without<Details>>,
    mut texts: Query<&mut Text, Without<DetailsText>>,
    details: Single<(&mut Node, &mut Visibility), With<Details>>,
    mut text: Single<&mut Text, With<DetailsText>>,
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
        let current = || {
            let effects = character
                .into_iter()
                .flat_map(|(statuses, focus)| effects(statuses, focus.copied()));
            burden.map(Effect::Burden).into_iter().chain(effects)
        };
        if !row.icons.iter().copied().eq(current().map(Effect::icon)) {
            row.icons = current().map(Effect::icon).collect();
            let mut list = commands.entity(entity);
            list.despawn_children();
            list.with_children(|row| {
                for effect in current() {
                    spawn_icon(row, &atlas, effect);
                }
            });
        } else if let Some(children) = children {
            for (&child, effect) in children.into_iter().zip(current()) {
                let (hovered, parts) = icons.get(child).unwrap();
                let mut shade = nodes.get_mut(parts[0]).unwrap();
                let height = effect.shade();
                if shade.height != height {
                    shade.height = height;
                }
                let mut text = texts.get_mut(parts[1]).unwrap();
                let level = effect.level();
                if level > 1 {
                    set_text(&mut text, level.to_string());
                } else if !text.is_empty() {
                    text.0.clear();
                }
                if hovered.get() {
                    tooltip = Some(effect.details());
                }
            }
        }
    }
    let (mut node, mut visibility) = details.into_inner();
    visibility.set_if_neq(shown(tooltip.is_some()));
    set_text(&mut text, tooltip.unwrap_or_default());
    if !text.is_empty()
        && let Some(cursor) = screen.cursor_position()
    {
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
        children![(DetailsText, label(&atlas, "", 20.0, TEXT))],
        Visibility::Hidden,
        GlobalZIndex(9),
        DespawnOnExit(AppState::Playing),
    ));
}

pub(super) struct StatusesPlugin;

impl Plugin for StatusesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Playing), spawn_details)
            .add_systems(
                Update,
                (update, update_shields)
                    .after(DrawSet::Input)
                    .run_if(in_state(AppState::Playing)),
            );
    }
}
