//! Face, name, health and mana in the top left corner: ours, and next to it
//! those of the selected character.

use bevy::{ecs::system::SystemParam, prelude::*};

use super::{
    GOLD, GREEN, INK, RED, SADDLE, SLOT, TEXT, button,
    guild::invite_in_guild,
    inspect::InspectWindow,
    label, set_text, shown,
    statuses::{self, BadgeFrame, Subject, Subjects},
    style::{INNER, Surface},
    text_button,
};
use crate::{
    actors::{ActorKind, Allegiance, Player, Position, Stance, side_of},
    battle::Team,
    combat::{
        cast::{Casting, Channeling},
        damage::Health,
        definition::Side,
        mana::Mana,
    },
    dungeons::{Slot, masquerade::Guise},
    guilds::{GuildCommand, GuildTag, OwnGuild, Permission},
    mounts::Riding,
    net::Online,
    online::LocalPlayer,
    render::{
        DrawSet,
        atlas::{Atlas, Sheet},
        names::name_color,
        portraits,
        scene::people::Solid,
        sprites::look,
    },
    selection::Selection,
    social::{Companions, SocialCommand},
    state::AppState,
};

/// The disc with the face, and the ring around it.
const FACE: f32 = 52.0;
const RIM: f32 = 3.0;
/// Name and bars. Two badges must end before the bar of the dragon.
const WIDTH: f32 = 118.0;
const BLUE: Color = Color::srgb_u8(64, 128, 255);
const SPELL: Color = Color::srgb_u8(222, 132, 32);
/// Around our own face.
const ME: Color = Color::srgb_u8(53, 182, 255);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Measure {
    Health,
    Mana,
    /// Health of the animal, in the saddle.
    Mount,
}

#[derive(Component)]
struct Badge(Subject);
#[derive(Component)]
struct Face(Subject);
#[derive(Component)]
struct Ring(Subject);
#[derive(Component)]
struct NameText(Subject);
#[derive(Component)]
struct Meter(Subject, Measure);
#[derive(Component)]
struct Fill(Subject, Measure);
#[derive(Component)]
struct Amount(Subject, Measure);
#[derive(Component)]
struct SpellMeter;
#[derive(Component)]
struct SpellFill;
#[derive(Component)]
struct SpellName;
#[derive(Component)]
struct InviteButton;
#[derive(Component)]
struct GuildInviteButton;

pub struct BadgesPlugin;

impl Plugin for BadgesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Playing), spawn)
            .add_systems(
                Update,
                (
                    show_faces,
                    write_names,
                    fill_meters,
                    show_spell,
                    show_invite,
                    show_guild_invite,
                )
                    .after(DrawSet::Input)
                    .run_if(in_state(AppState::Playing)),
            );
    }
}

fn spawn(mut commands: Commands, atlas: Res<Atlas>) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(14),
                top: px(14),
                column_gap: px(8),
                ..default()
            },
            Pickable::IGNORE,
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|row| {
            spawn_badge(row, &atlas, Subject::Player);
            spawn_badge(row, &atlas, Subject::Selected);
        });
}

fn spawn_badge(row: &mut ChildSpawnerCommands, atlas: &Atlas, owner: Subject) {
    let paper = INK.with_alpha(0.94);
    let mut badge = row.spawn((
        Badge(owner),
        BadgeFrame(owner),
        Node {
            padding: px(5).all(),
            column_gap: px(7),
            align_items: AlignItems::Center,
            ..default()
        },
        Surface::Trim,
        BackgroundColor(paper),
        Visibility::Hidden,
        Pickable::IGNORE,
    ));
    // Ours is a button too: it tells everything about us.
    if owner == Subject::Player {
        button(&mut badge, paper);
        badge.insert(Pickable::default()).observe(
            |click: On<PointerClick>,
             player: Single<Entity, With<crate::online::LocalPlayer>>,
             mut window: ResMut<InspectWindow>| {
                if click.button == PointerButton::Primary {
                    window.0 = (window.0 != Some(*player)).then_some(*player);
                }
            },
        );
    }
    badge.with_children(|badge| {
        // Ours are beside the badge, where they can be large.
        if owner == Subject::Selected {
            badge.spawn(statuses::row(owner));
        }
        let mut face = badge.spawn((Ring(owner), face_frame()));
        // The face of the others opens what they wear and cast.
        if owner == Subject::Selected {
            face.insert(Pickable::default()).observe(inspect_selected);
        }
        face.with_child((
            Face(owner),
            face_node(),
            atlas.picture(Sheet::Portraits, portraits::face(ActorKind::Player, None)),
            Pickable::IGNORE,
        ));
        badge
            .spawn((
                Node {
                    width: px(WIDTH),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(2),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|column| {
                column
                    .spawn((
                        Node {
                            // A long name is cut, and moves nothing.
                            height: px(20),
                            align_items: AlignItems::Center,
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .with_child((
                        NameText(owner),
                        label(atlas, "", 21.0, GOLD),
                        TextLayout::no_wrap(),
                    ));
                spawn_meter(column, atlas, owner, Measure::Health);
                spawn_meter(column, atlas, owner, Measure::Mana);
                spawn_meter(column, atlas, owner, Measure::Mount);
                if owner == Subject::Selected {
                    spawn_spell(column, atlas);
                    spawn_invite(column, atlas);
                    spawn_guild_invite(column, atlas);
                }
            });
    });
}

fn inspect_selected(
    click: On<PointerClick>,
    selection: Res<Selection>,
    mut window: ResMut<InspectWindow>,
) {
    if click.button == PointerButton::Primary {
        let is_open = window.0.is_some() && window.0 == selection.0;
        window.0 = selection.0.filter(|_| !is_open);
    }
}

fn spawn_invite(column: &mut ChildSpawnerCommands, atlas: &Atlas) {
    text_button(column, atlas, "Invita", SLOT)
        .insert(InviteButton)
        .observe(
            |_: On<PointerClick>,
             selection: Res<Selection>,
             people: Query<&Player>,
             mut commands: MessageWriter<SocialCommand>| {
                if let Some(player) = selection.0.and_then(|entity| people.get(entity).ok()) {
                    commands.write(SocialCommand::Invite {
                        name: player.name.clone(),
                    });
                }
            },
        );
}

/// Only for real people who can join. In a dungeon there is never a button, or
/// its absence would tell who wears a mask.
fn show_invite(
    online: Option<Res<Online>>,
    selection: Res<Selection>,
    companions: Res<Companions>,
    me: Single<(&Position, Has<Team>), With<LocalPlayer>>,
    people: Query<&Player, Without<Team>>,
    mut button: Single<&mut Node, With<InviteButton>>,
) {
    let (at, is_in_battle) = *me;
    let player = selection.0.and_then(|entity| people.get(entity).ok());
    let is_companion = |player: &Player| {
        let mut names = companions.0.iter().map(|companion| &companion.name);
        names.any(|name| *name == player.name)
    };
    let is_shown = online.is_some()
        && !is_in_battle
        && Slot::at(at.0).is_none()
        && player.is_some_and(|player| !is_companion(player));
    let display = if is_shown {
        Display::Flex
    } else {
        Display::None
    };
    if button.display != display {
        button.display = display;
    }
}

fn spawn_guild_invite(column: &mut ChildSpawnerCommands, atlas: &Atlas) {
    invite_in_guild(column, atlas)
        .insert(GuildInviteButton)
        .observe(
            |_: On<PointerClick>,
             selection: Res<Selection>,
             people: Query<&Player>,
             mut commands: MessageWriter<GuildCommand>| {
                if let Some(player) = selection.0.and_then(|entity| people.get(entity).ok()) {
                    commands.write(GuildCommand::Invite {
                        name: player.name.clone(),
                    });
                }
            },
        );
}

/// Only for who may invite, and only on who has no guild. As above, never in a
/// dungeon.
fn show_guild_invite(
    online: Option<Res<Online>>,
    selection: Res<Selection>,
    guild: Res<OwnGuild>,
    me: Single<&Position, With<LocalPlayer>>,
    people: Query<(), (With<Player>, Without<GuildTag>, Without<LocalPlayer>)>,
    mut button: Single<&mut Node, With<GuildInviteButton>>,
) {
    let may = guild
        .view
        .as_ref()
        .is_some_and(|view| view.has(Permission::Invite));
    let is_shown = online.is_some()
        && may
        && Slot::at(me.0).is_none()
        && selection.0.is_some_and(|entity| people.contains(entity));
    let display = if is_shown {
        Display::Flex
    } else {
        Display::None
    };
    if button.display != display {
        button.display = display;
    }
}

/// What the selected character is casting, only while it does.
fn spawn_spell(column: &mut ChildSpawnerCommands, atlas: &Atlas) {
    column
        .spawn((
            SpellMeter,
            Node {
                display: Display::None,
                height: px(18),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                overflow: Overflow::clip(),
                border_radius: INNER,
                ..default()
            },
            BackgroundColor(INK),
            Pickable::IGNORE,
        ))
        .with_children(|meter| {
            meter.spawn((
                SpellFill,
                Node {
                    border: px(3).top(),
                    border_radius: INNER,
                    position_type: PositionType::Absolute,
                    left: px(0),
                    top: px(0),
                    height: percent(100),
                    ..default()
                },
                BackgroundColor(SPELL),
                BorderColor::all(SPELL.lighter(0.16)),
                Pickable::IGNORE,
            ));
            meter.spawn((
                SpellName,
                label(atlas, "", 17.0, TEXT),
                TextLayout::no_wrap(),
            ));
        });
}

type Caster = (
    Option<&'static Casting>,
    Option<&'static Channeling>,
    Has<Guise>,
);

fn show_spell(
    subjects: Subjects,
    casters: Query<Caster>,
    mut meter: Single<&mut Node, With<SpellMeter>>,
    mut fill: Single<&mut Node, (With<SpellFill>, Without<SpellMeter>)>,
    mut name: Single<&mut Text, With<SpellName>>,
) {
    let caster = subjects
        .entity(Subject::Selected)
        .and_then(|entity| casters.get(entity).ok());
    let now = caster.and_then(|(casting, channeling, is_masked)| {
        let (spell, part) = casting
            .map(|casting| (casting.spell, casting.progress()))
            .or(channeling.map(|channeling| (channeling.spell, channeling.left())))?;
        // The spells of who wears a mask would tell that it does.
        Some((if is_masked { "" } else { spell.def().name }, part))
    });
    let display = if now.is_some() {
        Display::Flex
    } else {
        Display::None
    };
    if meter.display != display {
        meter.display = display;
    }
    if let Some((spell, part)) = now {
        fill.width = percent(part * 100.0);
        set_text(&mut name, spell.to_owned());
    }
}

fn spawn_meter(column: &mut ChildSpawnerCommands, atlas: &Atlas, owner: Subject, measure: Measure) {
    column
        .spawn((
            Meter(owner, measure),
            Node {
                height: px(16),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: INNER,
                ..default()
            },
            BackgroundColor(INK),
            Pickable::IGNORE,
        ))
        .with_children(|meter| {
            meter.spawn((
                Fill(owner, measure),
                Node {
                    border_radius: INNER,
                    position_type: PositionType::Absolute,
                    left: px(0),
                    top: px(0),
                    width: percent(100),
                    height: percent(100),
                    border: px(3).top(),
                    ..default()
                },
                BackgroundColor::default(),
                Pickable::IGNORE,
            ));
            if measure == Measure::Health {
                meter.spawn(statuses::shield(owner));
            }
            meter.spawn((Amount(owner, measure), label(atlas, "", 18.0, Color::WHITE)));
        });
}

type Character = (
    &'static ActorKind,
    Allegiance,
    Option<&'static Player>,
    Option<&'static Guise>,
    Option<&'static Solid>,
    &'static Health,
    Option<&'static Mana>,
    Option<&'static Riding>,
);

/// The characters that have a badge.
#[derive(SystemParam)]
struct Shown<'w, 's> {
    subjects: Subjects<'w, 's>,
    characters: Query<'w, 's, Character>,
}

impl Shown<'_, '_> {
    fn get(
        &self,
        owner: Subject,
    ) -> Option<<Character as bevy::ecs::query::QueryData>::Item<'_, '_>> {
        self.characters.get(self.subjects.entity(owner)?).ok()
    }

    fn is_friend(&self, owner: Subject) -> bool {
        let stance = |owner| self.get(owner).map(|(_, stance, ..)| Stance::from(stance));
        match (stance(Subject::Player), stance(owner)) {
            (Some(me), Some(other)) => side_of(me, other) == Side::Allied,
            _ => false,
        }
    }

    fn measure(&self, owner: Subject, measure: Measure) -> Option<(f32, f32)> {
        let (.., health, mana, riding) = self.get(owner)?;
        match measure {
            Measure::Mount => riding.map(|riding| (riding.health.current, riding.health.max)),
            Measure::Health => Some((health.current, health.max)),
            Measure::Mana => mana.map(|mana| (mana.current, mana.max)),
        }
    }
}

fn show_faces(
    people: Shown,
    mut badges: Query<(&Badge, &mut Visibility)>,
    mut faces: Query<(&Face, &mut ImageNode)>,
    mut rings: Query<(&Ring, &mut BorderColor)>,
) {
    for (badge, mut visibility) in &mut badges {
        visibility.set_if_neq(shown(people.get(badge.0).is_some()));
    }
    for (face, mut image) in &mut faces {
        let Some((kind, _, _, guise, solid, ..)) = people.get(face.0) else {
            continue;
        };
        let hero = solid.and_then(Solid::hero);
        let rect = Some(portraits::face(look(*kind, guise), hero).rect());
        if image.rect != rect {
            image.rect = rect;
        }
    }
    for (ring, mut color) in &mut rings {
        let wanted = match ring.0 {
            Subject::Player => ME,
            owner if people.is_friend(owner) => GREEN,
            _ => RED,
        };
        color.set_if_neq(BorderColor::all(wanted));
    }
}

/// A face, all over the disc of [`face_frame`].
pub(super) fn face_node() -> Node {
    Node {
        width: percent(100),
        height: percent(100),
        border_radius: BorderRadius::MAX,
        ..default()
    }
}

/// The disc with a face, empty.
pub(super) fn face_frame() -> impl Bundle {
    (
        Node {
            width: px(FACE),
            height: px(FACE),
            flex_shrink: 0.0,
            border: px(RIM).all(),
            border_radius: BorderRadius::MAX,
            ..default()
        },
        Surface::Trim,
        BackgroundColor(SLOT),
        BorderColor::all(ME),
        Pickable::IGNORE,
    )
}

fn write_names(people: Shown, mut names: Query<(&NameText, &mut Text, &mut TextColor)>) {
    let me = people
        .get(Subject::Player)
        .map(|(_, me, ..)| Stance::from(me));
    for (name, mut text, mut color) in &mut names {
        let Some((kind, stance, player, guise, ..)) = people.get(name.0) else {
            continue;
        };
        let name = match (player, guise) {
            (Some(player), _) if !player.name.is_empty() => &player.name,
            (_, Some(guise)) => &guise.0,
            // Titles such as "the ashen one" do not fit.
            _ => kind.def().name.split(',').next().unwrap_or_default(),
        };
        set_text(&mut text, name.to_owned());
        color.set_if_neq(TextColor(name_color(me, stance.into())));
    }
}

fn fill_meters(
    people: Shown,
    mut meters: Query<(&Meter, &mut Node), Without<Fill>>,
    mut fills: Query<(&Fill, &mut Node, &mut BackgroundColor, &mut BorderColor)>,
    mut amounts: Query<(&Amount, &mut Text)>,
) {
    for (meter, mut node) in &mut meters {
        // Who is on foot has no animal.
        let display = if people.measure(meter.0, meter.1).is_some() {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
    }
    for (fill, mut node, mut color, mut edge) in &mut fills {
        if let Some((current, max)) = people.measure(fill.0, fill.1) {
            let width = percent((current / max.max(1.0)).clamp(0.0, 1.0) * 100.0);
            if node.width != width {
                node.width = width;
            }
        }
        let wanted = match fill.1 {
            Measure::Mana => BLUE,
            Measure::Mount => SADDLE,
            Measure::Health if people.is_friend(fill.0) => GREEN,
            Measure::Health => RED,
        };
        if color.0 != wanted {
            color.0 = wanted;
            *edge = BorderColor::all(wanted.lighter(0.12));
        }
    }
    for (amount, mut text) in &mut amounts {
        if let Some((current, max)) = people.measure(amount.0, amount.1) {
            // Whoever has a little health left is not at zero.
            let current = match amount.1 {
                Measure::Health | Measure::Mount => current.ceil(),
                Measure::Mana => current.floor(),
            };
            set_text(&mut text, format!("{current:.0} / {max:.0}"));
        }
    }
}
