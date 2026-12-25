//! The dragon's chest and the items on the ground.

use bevy::{prelude::*, sprite::Anchor};

use super::Shadow;
use crate::{
    actors::Position,
    items::{
        chest::{AtChest, Chest},
        drops::GroundItem,
    },
    render::{
        Zoom,
        atlas::{Atlas, Sheet, item_icon, set_frame},
        frames, snapped,
    },
    state::AppState,
    world::{grid::Map, iso::depth},
};

const CHEST_TIME: f32 = 0.4;

/// How open the lid is, from 0 to 1.
#[derive(Component)]
pub(super) struct ChestSprite(f32);

pub(super) fn spawn_chest(mut commands: Commands, atlas: Res<Atlas>, map: Res<Map>) {
    let at = map.arena.chest;
    commands
        .spawn((
            ChestSprite(0.0),
            atlas.sprite(Sheet::Environment, &frames::CHEST[0][0]),
            Transform::from_translation(snapped(at).extend(depth(at))),
            DespawnOnExit(AppState::Playing),
        ))
        .with_child((
            Shadow,
            atlas.sprite(Sheet::Environment, &frames::SHADOW_MEDIUM[0][0]),
        ));
}

pub(super) fn update_chest(
    time: Res<Time>,
    chest: Res<Chest>,
    looters: Query<(), With<AtChest>>,
    sprite: Single<(&mut ChestSprite, &mut Sprite, &mut Anchor)>,
) {
    let (mut lid, mut sprite, mut anchor) = sprite.into_inner();
    let is_open = chest.is_unlocked || !looters.is_empty();
    let way = if is_open { 1.0 } else { -1.0 };
    lid.0 = (lid.0 + way * time.delta_secs() / CHEST_TIME).clamp(0.0, 1.0);
    let frames = &frames::CHEST[0];
    let index = (lid.0 * (frames.len() - 1) as f32).round() as usize;
    set_frame(&mut sprite, &mut anchor, &frames[index], false);
}

pub(super) fn dress_items(
    mut commands: Commands,
    atlas: Res<Atlas>,
    items: Query<(Entity, &GroundItem, &Position), Without<Sprite>>,
) {
    for (entity, item, position) in &items {
        let (sprite, _) = atlas.sprite(Sheet::Effects, item_icon(item.0.id));
        commands
            .entity(entity)
            .insert((
                sprite,
                Anchor::BOTTOM_CENTER,
                Transform::from_translation(snapped(position.0).extend(depth(position.0))),
            ))
            .with_child((
                Shadow,
                atlas.sprite(Sheet::Environment, &frames::SHADOW_SMALL[0][0]),
            ));
    }
}

pub(super) fn float_items(
    time: Res<Time>,
    zoom: Res<Zoom>,
    mut items: Query<(&Position, &mut Transform), With<GroundItem>>,
) {
    let lift = (time.elapsed_secs() * 3.0).sin() * 1.5 + 3.0;
    for (position, mut transform) in &mut items {
        let at = snapped(position.0) + Vec2::new(0.0, lift);
        transform.translation.y = zoom.fit(at).y;
    }
}
