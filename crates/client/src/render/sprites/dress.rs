//! Gives a body to the characters that the rules create.

use bevy::{prelude::*, sprite::Anchor};

use super::{
    BAR_FRAME, BAR_HEIGHT, BAR_WIDTH, Bar, BarFill, Shadow, WeaponSprite, animate::Visual,
    frame_of, holds_weapons, is_big, sheet_of,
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
    ui::{
        INK, SADDLE,
        skin::{HeadPiece, Metal},
    },
    world::grid::Map,
};

pub(super) fn dress_characters(
    mut commands: Commands,
    atlas: Res<Atlas>,
    metal: Res<Metal>,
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
                    spawn_bar(parts, &metal, Bar::Animal, SADDLE);
                }
                // The health of the big ones is at the top of the screen.
                if !is_big {
                    spawn_bar(parts, &metal, Bar::Own, OWN_BAR);
                }
            });
    }
}

/// The dark lines that cut a bar in equal parts.
const NOTCHES: usize = 3;
const NOTCH_WIDTH: f32 = 0.7;

/// The height is given to the bar when it shows, and to the one of the health
/// the colour of its side.
fn spawn_bar(parts: &mut ChildSpawnerCommands, metal: &Metal, bar: Bar, color: Color) {
    parts
        .spawn((
            bar,
            metal.over_head(HeadPiece::Frame, Color::WHITE, BAR_FRAME),
            Transform::from_xyz(0.0, 0.0, 0.02),
            Visibility::Hidden,
        ))
        .with_children(|inside| {
            inside.spawn((
                BarFill,
                metal.over_head(HeadPiece::Fill, color, Vec2::new(BAR_WIDTH, BAR_HEIGHT)),
                Anchor::CENTER_LEFT,
                Transform::from_xyz(-BAR_WIDTH / 2.0, 0.0, 0.01),
            ));
            if bar == Bar::Own {
                for index in 1..=NOTCHES {
                    let part = index as f32 / (NOTCHES + 1) as f32;
                    let size = Vec2::new(NOTCH_WIDTH, BAR_HEIGHT);
                    inside.spawn((
                        metal.over_head(HeadPiece::Plain, INK.with_alpha(0.55), size),
                        Transform::from_xyz((part - 0.5) * BAR_WIDTH, 0.0, 0.015),
                    ));
                }
            }
        });
}
