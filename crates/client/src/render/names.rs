//! Names over the heads of the other players, of who looks like one and over the
//! sacks, a mark over the enemies that are after the player, and the amount of
//! the pile of Gold under the mouse.

use bevy::prelude::*;

use super::{DrawSet, Zoom, atlas::Atlas, sprites::height, territory::side_color};
use crate::{
    actors::{ActorKind, Allegiance, Faction, Player, Position, Stance, side_of, threat::Prey},
    combat::{damage::Dead, definition::Side},
    dungeons::{Slot, masquerade::Guise},
    guilds::{GuildId, GuildTag},
    input::Pointer,
    items::{pile::GoldPile, sack::Sack},
    mounts::Riding,
    online::LocalPlayer,
    siege::{Side as SiegeSide, SideId},
    social::Companions,
    ui::{GOLD, TAB_COLORS, gold_text},
};

const SIZE: f32 = 10.0;
/// A companion is easier to find in a crowd.
const COMPANION_SIZE: f32 = 13.0;
/// Pixels from the ground to the name of a sack.
const SACK_RISE: f32 = 21.0;
/// Pixels from the ground to the amount of a pile of Gold.
const PILE_RISE: f32 = 15.0;
/// Names are almost white: the side has its full colour on the bar.
const NEUTRAL: Color = Color::srgb_u8(255, 250, 240);
const FRIEND: Color = Color::srgb_u8(186, 232, 255);
const OPPONENT: Color = Color::srgb_u8(255, 194, 206);
const DANGER: Color = Color::srgb_u8(255, 61, 104);

/// The bars of health: our own, and those of the others.
pub const OWN_BAR: Color = Color::srgb_u8(47, 220, 122);
const FRIEND_BAR: Color = Color::srgb_u8(53, 182, 255);
const OPPONENT_BAR: Color = Color::srgb_u8(255, 61, 104);
const NEUTRAL_BAR: Color = Color::srgb_u8(255, 184, 72);

/// How it was written.
#[derive(Component, Clone, Copy, PartialEq)]
struct NameTag {
    color: Color,
    rise: f32,
    size: f32,
    side: Option<SideId>,
    /// The guild under the name, and its color.
    guild: Option<(GuildId, u8)>,
}

/// The guild written under a name, or else the side of the siege.
#[derive(Component)]
struct GuildLine;

/// Of the name of a guild or of a side, and pixels it takes under the name of a
/// person.
const SIDE_SIZE: f32 = 8.0;
const SIDE_LINE: f32 = 9.0;

/// Over an enemy that attacks this player.
#[derive(Component)]
struct Danger;

/// The text over a sack.
#[derive(Component)]
struct Named(Entity);

/// How much a pile of Gold is, while the mouse is over it.
#[derive(Component)]
struct PileLine;

pub struct NamesPlugin;

impl Plugin for NamesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (write_names, mark_hunters, name_sacks, name_pile).in_set(DrawSet::Dress),
        );
    }
}

/// The first for friends, the second for opponents, the last for the others.
fn by_side(me: Option<Stance>, other: Stance, colors: [Color; 3]) -> Color {
    let [friend, opponent, neutral] = colors;
    if me.is_some_and(|me| side_of(me, other) == Side::Allied) {
        friend
    } else if other.is_in_battle() || other.faction() == Faction::Enemies {
        opponent
    } else {
        // In the open world people are not opponents until they behave so.
        neutral
    }
}

/// How a name is written for `me`: a little blue friends, a little red opponents.
pub fn name_color(me: Option<Stance>, other: Stance) -> Color {
    by_side(me, other, [FRIEND, OPPONENT, NEUTRAL])
}

/// The bar of health of somebody else. Who wears a mask has that of a stranger,
/// or everybody would know.
pub fn bar_color(me: Option<Stance>, other: Stance, is_disguised: bool) -> Color {
    if is_disguised {
        return NEUTRAL_BAR;
    }
    by_side(me, other, [FRIEND_BAR, OPPONENT_BAR, NEUTRAL_BAR])
}

/// Names are written again when the zoom changes, to stay sharp, and when
/// somebody changes side, joins the party or gets on an animal.
fn write_names(
    mut commands: Commands,
    atlas: Res<Atlas>,
    zoom: Res<Zoom>,
    companions: Res<Companions>,
    me: Query<Allegiance, With<LocalPlayer>>,
    place: Query<&Position, With<LocalPlayer>>,
    players: Query<
        (
            Entity,
            &Player,
            Allegiance,
            Has<Riding>,
            Option<&SiegeSide>,
            Option<&GuildTag>,
        ),
        Without<LocalPlayer>,
    >,
    guises: Query<(Entity, &Guise), Without<Player>>,
    mut unmasked: RemovedComponents<Guise>,
    old: Query<(Entity, &ChildOf, &NameTag)>,
    old_guilds: Query<(Entity, &ChildOf), With<GuildLine>>,
) {
    for entity in unmasked.read().filter(|entity| !guises.contains(*entity)) {
        // With the character its name went away too.
        for (tag, ..) in old.iter().filter(|(_, owner, _)| owner.parent() == entity) {
            commands.entity(tag).try_despawn();
        }
    }
    let me = me.single().ok().map(Stance::from);
    let size_of = |name: &str| {
        let mut names = companions.0.iter().map(|companion| &companion.name);
        if names.any(|other| other == name) {
            COMPANION_SIZE
        } else {
            SIZE
        }
    };
    // In a dungeon nobody's guild is shown, or it would find who wears a mask.
    let is_in_dungeon = place.single().is_ok_and(|at| Slot::at(at.0).is_some());
    let players = players
        .iter()
        .filter(|(_, player, ..)| !player.name.is_empty())
        .map(|(entity, player, other, is_riding, side, guild)| {
            (
                entity,
                &player.name,
                name_color(me, other.into()),
                size_of(&player.name),
                is_riding,
                // Who has a guild shows that, and not the side of the siege.
                side.filter(|_| guild.is_none()).map(|side| side.id),
                guild.filter(|_| !is_in_dungeon),
            )
        });
    // Who only looks like a player has the name of a stranger, or everybody
    // would know.
    let guises = guises
        .iter()
        .map(|(entity, guise)| (entity, &guise.0, NEUTRAL, SIZE, false, None, None));
    for (entity, name, color, size, is_riding, side, guild) in players.chain(guises) {
        // Over the bars, which are two in the saddle.
        let under = height(ActorKind::Player, is_riding) + if is_riding { 19.0 } else { 14.0 };
        // With a second line the name makes room for it.
        let is_tall = side.is_some() || guild.is_some();
        let rise = under + if is_tall { SIDE_LINE } else { 0.0 };
        let new = NameTag {
            color,
            rise,
            size,
            side,
            guild: guild.map(|guild| (guild.id, guild.color)),
        };
        let tag = old.iter().find(|(_, owner, _)| owner.parent() == entity);
        if let Some((tag, _, written)) = tag {
            if *written == new && !zoom.is_changed() {
                continue;
            }
            commands.entity(tag).despawn();
        }
        for (line, _) in old_guilds
            .iter()
            .filter(|(_, owner)| owner.parent() == entity)
        {
            commands.entity(line).despawn();
        }
        commands
            .entity(entity)
            .with_child((new, line_of(size, &atlas, &zoom, name, color, rise)));
        let second = match (guild, side) {
            (Some(guild), _) => {
                let color = TAB_COLORS.get(usize::from(guild.color));
                Some((guild.name.as_str(), color.copied().unwrap_or(NEUTRAL)))
            }
            (None, Some(side)) => Some((side.name(), side_color(side))),
            (None, None) => None,
        };
        if let Some((text, color)) = second {
            let text = line_of(SIDE_SIZE, &atlas, &zoom, text, color, under);
            commands.entity(entity).with_child((GuildLine, text));
        }
    }
}

/// A "!" over the living enemies that chose this player, written again when the
/// zoom changes.
fn mark_hunters(
    mut commands: Commands,
    atlas: Res<Atlas>,
    zoom: Res<Zoom>,
    me: Query<Entity, With<LocalPlayer>>,
    enemies: Query<(Entity, &ActorKind, &Prey, Has<Dead>)>,
    marks: Query<(Entity, &ChildOf), With<Danger>>,
) {
    let me = me.single().ok();
    for (enemy, kind, prey, is_dead) in &enemies {
        let is_after_me = me.is_some() && prey.0 == me && !is_dead;
        let old = marks.iter().find(|(_, owner)| owner.parent() == enemy);
        if is_after_me == old.is_some() && !zoom.is_changed() {
            continue;
        }
        if let Some((mark, _)) = old {
            commands.entity(mark).despawn();
        }
        if is_after_me {
            // Over the bars, like the names.
            let rise = height(*kind, false) + 14.0;
            commands
                .entity(enemy)
                .with_child((Danger, line(&atlas, &zoom, "!", DANGER, rise)));
        }
    }
}

/// Who left each sack, written again when the zoom changes.
fn name_sacks(
    mut commands: Commands,
    atlas: Res<Atlas>,
    zoom: Res<Zoom>,
    sacks: Query<(Entity, &Sack, Option<&Named>)>,
) {
    for (entity, sack, old) in &sacks {
        if old.is_some() && !zoom.is_changed() {
            continue;
        }
        if let Some(Named(tag)) = old {
            commands.entity(*tag).despawn();
        }
        let text = line(&atlas, &zoom, &sack.name, NEUTRAL, SACK_RISE);
        // The picture of the sack can be hidden: see `scene/props.rs`.
        let tag = commands
            .spawn((text, Visibility::Visible, ChildOf(entity)))
            .id();
        commands.entity(entity).insert(Named(tag));
    }
}

/// The amount of the pile under the mouse.
fn name_pile(
    mut commands: Commands,
    atlas: Res<Atlas>,
    zoom: Res<Zoom>,
    pointer: Res<Pointer>,
    piles: Query<&GoldPile>,
    lines: Query<(Entity, &ChildOf), With<PileLine>>,
) {
    let under = pointer.pile.filter(|&pile| piles.contains(pile));
    let mut is_there = false;
    for (old, owner) in &lines {
        if under == Some(owner.parent()) && !zoom.is_changed() {
            is_there = true;
        } else {
            commands.entity(old).try_despawn();
        }
    }
    let Some(pile) = under.filter(|_| !is_there) else {
        return;
    };
    if let Ok(amount) = piles.get(pile).map(|pile| pile.amount) {
        let text = line(&atlas, &zoom, &gold_text(amount), GOLD, PILE_RISE);
        commands.spawn((PileLine, text, ChildOf(pile)));
    }
}

/// A line of text over something, sharp at this zoom.
pub(super) fn line(atlas: &Atlas, zoom: &Zoom, text: &str, color: Color, rise: f32) -> impl Bundle {
    line_of(SIZE, atlas, zoom, text, color, rise)
}

fn line_of(
    size: f32,
    atlas: &Atlas,
    zoom: &Zoom,
    text: &str,
    color: Color,
    rise: f32,
) -> impl Bundle {
    (
        Text2d::new(text),
        atlas.font(size / zoom.scale),
        TextColor(color),
        Transform::from_xyz(0.0, rise, 0.04).with_scale(Vec3::splat(zoom.scale)),
        children![atlas.text_shadow(text.to_owned(), size, zoom.scale)],
    )
}
