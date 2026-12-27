//! Names over the heads of the other players, of who looks like one and over the
//! sacks, and a mark over the enemies that are after the player.

use bevy::prelude::*;

use super::{DrawSet, Zoom, atlas::Atlas, sprites::height};
use crate::{
    actors::{ActorKind, Allegiance, Faction, Player, Stance, side_of, threat::Prey},
    combat::{damage::Dead, definition::Side},
    dungeons::masquerade::Guise,
    items::sack::Sack,
    mounts::Riding,
    online::LocalPlayer,
    social::Companions,
};

const SIZE: f32 = 10.0;
/// A companion is easier to find in a crowd.
const COMPANION_SIZE: f32 = 13.0;
/// Pixels from the ground to the name of a sack.
const SACK_RISE: f32 = 21.0;
const NEUTRAL: Color = Color::srgb_u8(240, 226, 200);
const FRIEND: Color = Color::srgb_u8(134, 226, 120);
const OPPONENT: Color = Color::srgb_u8(255, 128, 112);

/// How it was written.
#[derive(Component, Clone, Copy, PartialEq)]
struct NameTag {
    color: Color,
    rise: f32,
    size: f32,
}

/// Over an enemy that attacks this player.
#[derive(Component)]
struct Danger;

/// The text over a sack.
#[derive(Component)]
struct Named(Entity);

pub struct NamesPlugin;

impl Plugin for NamesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (write_names, mark_hunters, name_sacks).in_set(DrawSet::Dress),
        );
    }
}

/// How a name is written for `me`: green friends, red opponents.
pub fn name_color(me: Option<Stance>, other: Stance) -> Color {
    if me.is_some_and(|me| side_of(me, other) == Side::Allied) {
        FRIEND
    } else if other.is_in_battle() || other.faction() == Faction::Enemies {
        OPPONENT
    } else {
        // In the open world people are not opponents until they behave so.
        NEUTRAL
    }
}

/// Names are written again when the zoom changes, to stay sharp, and when
/// somebody changes side, joins the party or gets on an animal.
fn write_names(
    mut commands: Commands,
    atlas: Res<Atlas>,
    zoom: Res<Zoom>,
    companions: Res<Companions>,
    me: Query<Allegiance, With<LocalPlayer>>,
    players: Query<(Entity, &Player, Allegiance, Has<Riding>), Without<LocalPlayer>>,
    guises: Query<(Entity, &Guise), Without<Player>>,
    mut unmasked: RemovedComponents<Guise>,
    old: Query<(Entity, &ChildOf, &NameTag)>,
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
    let players = players
        .iter()
        .filter(|(_, player, ..)| !player.name.is_empty())
        .map(|(entity, player, other, is_riding)| {
            (
                entity,
                &player.name,
                name_color(me, other.into()),
                size_of(&player.name),
                is_riding,
            )
        });
    // Who only looks like a player has the name of a stranger, or everybody
    // would know.
    let guises = guises
        .iter()
        .map(|(entity, guise)| (entity, &guise.0, NEUTRAL, SIZE, false));
    for (entity, name, color, size, is_riding) in players.chain(guises) {
        // Over the bars, which are two in the saddle.
        let rise = height(ActorKind::Player, is_riding) + if is_riding { 19.0 } else { 14.0 };
        let new = NameTag { color, rise, size };
        let tag = old.iter().find(|(_, owner, _)| owner.parent() == entity);
        if let Some((tag, _, written)) = tag {
            if *written == new && !zoom.is_changed() {
                continue;
            }
            commands.entity(tag).despawn();
        }
        commands
            .entity(entity)
            .with_child((new, line_of(size, &atlas, &zoom, name, color, rise)));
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
                .with_child((Danger, line(&atlas, &zoom, "!", OPPONENT, rise)));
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
        let tag = commands.spawn((text, ChildOf(entity))).id();
        commands.entity(entity).insert(Named(tag));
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
        let tag = commands.spawn((text, ChildOf(entity))).id();
        commands.entity(entity).insert(Named(tag));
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
