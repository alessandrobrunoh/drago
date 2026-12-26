//! Gives a body to the characters that the rules create.

use bevy::{prelude::*, sprite::Anchor};

use super::{
    Aura, BAR_WIDTH, Bar, BarFill, RuneSigil, Shadow, Stars, WeaponSprite, animate::Visual,
    frame_of, height, holds_weapons, is_big, is_masked, sheet_of,
};
use crate::{
    actors::{ActorKind, Facing, Position},
    items::catalog::Rune,
    render::{
        Drawn, Glide,
        atlas::{Atlas, Sheet, rune_icon},
        frames, standing,
    },
    ui::SADDLE,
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
                parts.spawn((
                    Stars,
                    atlas.sprite(Sheet::Effects, &frames::STARS[0][0]),
                    Transform::from_xyz(0.0, height(kind, false) + 2.0, 0.03),
                    Visibility::Hidden,
                ));
                if holds_weapons(kind) {
                    parts.spawn((
                        WeaponSprite,
                        atlas.sprite(Sheet::Weapons, &frames::WEAPONS[0][0]),
                        Transform::from_xyz(0.0, 0.0, 0.01),
                    ));
                    parts.spawn((
                        RuneSigil,
                        atlas.sprite(Sheet::Runes, rune_icon(Rune::Fire)),
                        Transform::from_xyz(0.0, 0.0, 0.02).with_scale(Vec3::splat(0.5)),
                        Visibility::Hidden,
                    ));
                }
                if kind == ActorKind::Player {
                    spawn_bar(parts, Bar::Animal, SADDLE);
                }
                // The health of the big ones is at the top of the screen.
                if !is_big {
                    parts.spawn((
                        Aura,
                        atlas.sprite(Sheet::Effects, &frames::AURAS[0][0]),
                        Transform::from_xyz(0.0, 0.0, -0.01),
                        Visibility::Hidden,
                    ));
                    let color = if kind == ActorKind::Player || is_masked(kind) {
                        Color::srgb_u8(99, 199, 77)
                    } else {
                        Color::srgb_u8(228, 59, 68)
                    };
                    spawn_bar(parts, Bar::Own, color);
                }
            });
    }
}

/// The height is given to the bar when it shows.
fn spawn_bar(parts: &mut ChildSpawnerCommands, bar: Bar, color: Color) {
    let block = |color: Color, size: Vec2| Sprite {
        color,
        custom_size: Some(size),
        ..default()
    };
    parts
        .spawn((
            bar,
            block(Color::srgb_u8(24, 20, 37), Vec2::new(BAR_WIDTH + 2.0, 4.0)),
            Transform::from_xyz(0.0, 0.0, 0.02),
            Visibility::Hidden,
        ))
        .with_child((
            BarFill,
            block(color, Vec2::new(BAR_WIDTH, 2.0)),
            Anchor::CENTER_LEFT,
            Transform::from_xyz(-BAR_WIDTH / 2.0, 0.0, 0.01),
        ));
}
