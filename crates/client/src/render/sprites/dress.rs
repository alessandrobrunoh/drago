//! Gives a body to the characters that the rules create.

use bevy::{prelude::*, sprite::Anchor};

use super::{
    BAR_EDGE, BAR_HEIGHT, BAR_WIDTH, Bar, BarFill, Shadow, WeaponSprite, animate::Visual, frame_of,
    holds_weapons, is_big, sheet_of,
};
use crate::{
    actors::{ActorKind, Facing, Position},
    render::{
        Drawn, Glide,
        atlas::{Atlas, Sheet},
        frames,
        names::OWN_BAR,
        standing,
    },
    ui::{INK, SADDLE},
    world::grid::Map,
};

pub(super) fn dress_characters(
    mut commands: Commands,
    atlas: Res<Atlas>,
    map: Res<Map>,
    characters: Query<(Entity, &ActorKind, &Position, &Facing), Without<Visual>>,
) {
    for (entity, &kind, position, facing) in &characters {
        let is_big = is_big(kind);
        let shadow = if is_big {
            &frames::SHADOW_DRAGON[0][0]
        } else {
            &frames::SHADOW_SMALL[0][0]
        };
        commands
            .entity(entity)
            .insert((
                Visual::new(position.0, facing.0),
                Glide::still(position.0),
                Drawn(position.0),
                atlas.sprite(sheet_of(kind), frame_of(kind, 0, 0)),
                standing(&map, position.0),
            ))
            .with_children(|parts| {
                parts.spawn((Shadow, atlas.sprite(Sheet::Environment, shadow)));
                if holds_weapons(kind) {
                    parts.spawn((
                        WeaponSprite,
                        atlas.sprite(Sheet::Weapons, &frames::WEAPONS[0][0]),
                        Transform::from_xyz(0.0, 0.0, 0.01),
                    ));
                }
                if kind == ActorKind::Player {
                    spawn_bar(parts, Bar::Animal, SADDLE);
                }
                // The health of the big ones is at the top of the screen.
                if !is_big {
                    spawn_bar(parts, Bar::Own, OWN_BAR);
                }
            });
    }
}

/// The dark lines that cut a bar in equal parts.
const NOTCHES: usize = 3;
const NOTCH_WIDTH: f32 = 0.7;

/// The height is given to the bar when it shows, and to the one of the health
/// the colour of its side.
fn spawn_bar(parts: &mut ChildSpawnerCommands, bar: Bar, color: Color) {
    // All on the same white picture, so they are drawn together.
    let block = |color: Color, size: Vec2| Sprite {
        color,
        custom_size: Some(size),
        ..default()
    };
    let frame = Vec2::new(BAR_WIDTH, BAR_HEIGHT) + 2.0 * BAR_EDGE;
    parts
        .spawn((
            bar,
            block(INK, frame),
            Transform::from_xyz(0.0, 0.0, 0.02),
            Visibility::Hidden,
        ))
        .with_children(|inside| {
            inside.spawn((
                BarFill,
                block(color, Vec2::new(BAR_WIDTH, BAR_HEIGHT)),
                Anchor::CENTER_LEFT,
                Transform::from_xyz(-BAR_WIDTH / 2.0, 0.0, 0.01),
            ));
            if bar == Bar::Own {
                for index in 1..=NOTCHES {
                    let part = index as f32 / (NOTCHES + 1) as f32;
                    inside.spawn((
                        block(INK.with_alpha(0.7), Vec2::new(NOTCH_WIDTH, BAR_HEIGHT)),
                        Transform::from_xyz((part - 0.5) * BAR_WIDTH, 0.0, 0.015),
                    ));
                }
            }
        });
}
