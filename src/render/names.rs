//! Names over the heads of the other players.

use bevy::{prelude::*, sprite::Text2dShadow};

use super::{DrawSet, Zoom, atlas::Atlas, sprites::height};
use crate::{
    actors::{ActorKind, Allegiance, Player, side_of},
    combat::definition::Side,
    online::LocalPlayer,
};

const SIZE: f32 = 10.0;
const NEUTRAL: Color = Color::srgb_u8(240, 226, 200);
const FRIEND: Color = Color::srgb_u8(134, 226, 120);
const OPPONENT: Color = Color::srgb_u8(255, 128, 112);

/// With the color it was written in.
#[derive(Component)]
struct NameTag(Color);

pub struct NamesPlugin;

impl Plugin for NamesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, write_names.in_set(DrawSet::Dress));
    }
}

/// Names are written again when the zoom changes, to stay sharp, and when
/// somebody changes side.
fn write_names(
    mut commands: Commands,
    atlas: Res<Atlas>,
    zoom: Res<Zoom>,
    me: Query<Allegiance, With<LocalPlayer>>,
    players: Query<(Entity, &Player, Allegiance), Without<LocalPlayer>>,
    old: Query<(Entity, &ChildOf, &NameTag)>,
) {
    let me = me.single().ok();
    for (entity, player, other) in &players {
        if player.name.is_empty() {
            continue;
        }
        let is_friend = me.is_some_and(|me| side_of(me.into(), other.into()) == Side::Allied);
        // In the open world people are not opponents until they behave so.
        let color = match other {
            _ if is_friend => FRIEND,
            (.., Some(_)) => OPPONENT,
            _ => NEUTRAL,
        };
        let tag = old.iter().find(|(_, owner, _)| owner.parent() == entity);
        if let Some((tag, _, written)) = tag {
            if written.0 == color && !zoom.is_changed() {
                continue;
            }
            commands.entity(tag).despawn();
        }
        commands.entity(entity).with_child((
            NameTag(color),
            Text2d::new(player.name.clone()),
            atlas.font(SIZE / zoom.scale),
            TextColor(color),
            Text2dShadow {
                offset: Vec2::new(1.0, -1.0) / zoom.scale,
                color: Color::srgba(0.08, 0.05, 0.12, 0.9),
            },
            Transform::from_xyz(0.0, height(ActorKind::Player) + 14.0, 0.04)
                .with_scale(Vec3::splat(zoom.scale)),
        ));
    }
}
