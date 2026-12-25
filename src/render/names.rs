//! Names over the heads of the other players.

use bevy::{prelude::*, sprite::Text2dShadow};

use super::{DrawSet, Zoom, atlas::Atlas, sprites::height};
use crate::{
    actors::{ActorKind, Player},
    online::LocalPlayer,
};

const SIZE: f32 = 10.0;

#[derive(Component)]
struct NameTag;

pub struct NamesPlugin;

impl Plugin for NamesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, write_names.in_set(DrawSet::Dress));
    }
}

/// Names are written again when the zoom changes, to stay sharp.
fn write_names(
    mut commands: Commands,
    atlas: Res<Atlas>,
    zoom: Res<Zoom>,
    players: Query<(Entity, Ref<Player>), Without<LocalPlayer>>,
    old: Query<(Entity, &ChildOf), With<NameTag>>,
) {
    for (entity, player) in &players {
        if player.name.is_empty() || !(player.is_added() || zoom.is_changed()) {
            continue;
        }
        for (tag, _) in old.iter().filter(|(_, owner)| owner.parent() == entity) {
            commands.entity(tag).despawn();
        }
        commands.entity(entity).with_child((
            NameTag,
            Text2d::new(player.name.clone()),
            atlas.font(SIZE / zoom.scale),
            TextColor(Color::srgb_u8(240, 226, 200)),
            Text2dShadow {
                offset: Vec2::new(1.0, -1.0) / zoom.scale,
                color: Color::srgba(0.08, 0.05, 0.12, 0.9),
            },
            Transform::from_xyz(0.0, height(ActorKind::Player) + 14.0, 0.04)
                .with_scale(Vec3::splat(zoom.scale)),
        ));
    }
}
