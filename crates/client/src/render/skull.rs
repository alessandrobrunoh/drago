//! The skull over a fallen person: a click on it finishes them.

use bevy::prelude::*;

use super::{Drawn, scene::lens::Lens};
use crate::{
    input::Pointer,
    state::AppState,
    ui::{GOLD, INK, TEXT},
    world::{grid::Map, iso::LAYER_LABEL},
};

/// Pixels of its badge.
const SIDE: f32 = 13.0;
/// Pixels from the ground to the middle of the badge.
const RISE: f32 = 24.0;

/// The skull now shown, over one fallen person.
#[derive(Component)]
pub(super) struct Skull {
    is_hovered: bool,
}

/// Where the skull of who lies at this point is drawn, and where a click counts.
pub fn skull_area(map: &Map, lens: &Lens, ground: Vec2) -> Rect {
    Rect::from_center_size(
        lens.label(map, ground, Vec2::new(0.0, RISE)),
        Vec2::splat(SIDE),
    )
}

pub(super) fn show_skull(
    mut commands: Commands,
    map: Res<Map>,
    lens: Res<Lens>,
    pointer: Res<Pointer>,
    people: Query<&Drawn>,
    mut skulls: Query<(Entity, &Skull, &mut Transform)>,
) {
    let wanted = pointer
        .finishable
        .and_then(|person| people.get(person).ok())
        .map(|drawn| skull_area(&map, &lens, drawn.0).center());
    let mut is_shown = false;
    for (entity, skull, mut transform) in &mut skulls {
        match wanted {
            Some(at) if skull.is_hovered == pointer.is_on_skull && !is_shown => {
                is_shown = true;
                transform.set_if_neq(Transform::from_translation(at.extend(LAYER_LABEL)));
            }
            _ => commands.entity(entity).despawn(),
        }
    }
    let Some(at) = wanted.filter(|_| !is_shown) else {
        return;
    };
    let is_hovered = pointer.is_on_skull;
    let border = if is_hovered { GOLD } else { TEXT };
    let part = |color: Color, size: Vec2, offset: Vec2, depth: f32| {
        (
            Sprite::from_color(color, size),
            Transform::from_translation(offset.extend(depth)),
        )
    };
    commands.spawn((
        Skull { is_hovered },
        Sprite::from_color(border, Vec2::splat(SIDE)),
        Transform::from_translation(at.extend(LAYER_LABEL)),
        DespawnOnExit(AppState::Playing),
        children![
            part(INK, Vec2::splat(SIDE - 2.0), Vec2::ZERO, 0.01),
            // The head, the jaw, the two eyes, the nose and the teeth.
            part(TEXT, Vec2::new(9.0, 5.0), Vec2::new(0.0, 1.5), 0.02),
            part(TEXT, Vec2::new(7.0, 1.0), Vec2::new(0.0, 4.5), 0.02),
            part(TEXT, Vec2::new(5.0, 3.0), Vec2::new(0.0, -2.5), 0.02),
            part(INK, Vec2::splat(2.0), Vec2::new(-2.5, 1.0), 0.03),
            part(INK, Vec2::splat(2.0), Vec2::new(2.5, 1.0), 0.03),
            part(INK, Vec2::splat(1.0), Vec2::new(0.0, -1.0), 0.03),
            part(INK, Vec2::new(1.0, 2.0), Vec2::new(-1.0, -3.0), 0.03),
            part(INK, Vec2::new(1.0, 2.0), Vec2::new(1.0, -3.0), 0.03),
        ],
    ));
}
