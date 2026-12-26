//! Names over the heads of the other players.

use bevy::prelude::*;

use super::{DrawSet, Zoom, atlas::Atlas, sprites::height};
use crate::{
    actors::{ActorKind, Allegiance, Faction, Player, Stance, side_of},
    combat::definition::Side,
    mounts::Riding,
    online::LocalPlayer,
};

const SIZE: f32 = 10.0;
const NEUTRAL: Color = Color::srgb_u8(240, 226, 200);
const FRIEND: Color = Color::srgb_u8(134, 226, 120);
const OPPONENT: Color = Color::srgb_u8(255, 128, 112);

/// With the color and the height it was written in.
#[derive(Component, PartialEq)]
struct NameTag(Color, f32);

pub struct NamesPlugin;

impl Plugin for NamesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, write_names.in_set(DrawSet::Dress));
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
/// somebody changes side or gets on an animal.
fn write_names(
    mut commands: Commands,
    atlas: Res<Atlas>,
    zoom: Res<Zoom>,
    me: Query<Allegiance, With<LocalPlayer>>,
    players: Query<(Entity, &Player, Allegiance, Has<Riding>), Without<LocalPlayer>>,
    old: Query<(Entity, &ChildOf, &NameTag)>,
) {
    let me = me.single().ok().map(Stance::from);
    for (entity, player, other, is_riding) in &players {
        if player.name.is_empty() {
            continue;
        }
        let color = name_color(me, other.into());
        // Over the bars, which are two in the saddle.
        let rise = height(ActorKind::Player, is_riding) + if is_riding { 19.0 } else { 14.0 };
        let new = NameTag(color, rise);
        let tag = old.iter().find(|(_, owner, _)| owner.parent() == entity);
        if let Some((tag, _, written)) = tag {
            if *written == new && !zoom.is_changed() {
                continue;
            }
            commands.entity(tag).despawn();
        }
        commands
            .entity(entity)
            .with_child((new, line(&atlas, &zoom, &player.name, color, rise)));
    }
}

/// A line of text over something, sharp at this zoom.
pub(super) fn line(atlas: &Atlas, zoom: &Zoom, text: &str, color: Color, rise: f32) -> impl Bundle {
    (
        Text2d::new(text),
        atlas.font(SIZE / zoom.scale),
        TextColor(color),
        Transform::from_xyz(0.0, rise, 0.04).with_scale(Vec3::splat(zoom.scale)),
        children![atlas.text_shadow(text.to_owned(), SIZE, zoom.scale)],
    )
}
