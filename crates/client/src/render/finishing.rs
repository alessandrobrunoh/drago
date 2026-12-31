//! The bar over who is finishing somebody, for everybody around to see.

use bevy::{platform::collections::HashMap, prelude::*, sprite::Anchor};

use super::{Drawn, scene::lens::Lens, sprites::height};
use crate::{
    actors::{ActorKind, player::Executing},
    config::FINISH_TIME,
    state::AppState,
    ui::{INK, TEXT},
    world::{grid::Map, iso::LAYER_LABEL},
};

/// Pixels of a full bar.
const WIDTH: f32 = 26.0;
/// Pixels from the top of the head to the bar.
const ABOVE: f32 = 14.0;

/// The bar over one executor.
#[derive(Component)]
pub(super) struct FinishingBar(Entity);

/// The part of the bar that grows.
#[derive(Component)]
pub(super) struct FinishingFill;

pub(super) fn show_finishing(
    mut commands: Commands,
    map: Res<Map>,
    lens: Res<Lens>,
    executors: Query<(Entity, &Executing, &Drawn)>,
    mut bars: Query<(Entity, &FinishingBar, &mut Transform, &Children)>,
    mut fills: Query<&mut Sprite, With<FinishingFill>>,
) {
    let mut wanted: HashMap<Entity, (Vec2, Vec2)> = executors
        .iter()
        .map(|(entity, executing, drawn)| {
            let rise = height(ActorKind::Player, false) + ABOVE;
            let place = lens.label(&map, drawn.0, Vec2::new(0.0, rise));
            let part = (executing.elapsed / FINISH_TIME).clamp(0.0, 1.0);
            (entity, (place, Vec2::new((WIDTH * part).round(), 2.0)))
        })
        .collect();
    for (entity, bar, mut transform, parts) in &mut bars {
        let Some((place, size)) = wanted.remove(&bar.0) else {
            commands.entity(entity).despawn();
            continue;
        };
        transform.set_if_neq(Transform::from_translation(place.extend(LAYER_LABEL)));
        for part in parts {
            if let Ok(mut fill) = fills.get_mut(*part)
                && fill.custom_size != Some(size)
            {
                fill.custom_size = Some(size);
            }
        }
    }
    for (executor, (place, size)) in wanted {
        commands.spawn((
            FinishingBar(executor),
            Sprite::from_color(INK, Vec2::new(WIDTH + 2.0, 4.0)),
            Transform::from_translation(place.extend(LAYER_LABEL)),
            DespawnOnExit(AppState::Playing),
            children![(
                FinishingFill,
                Sprite::from_color(TEXT, size),
                Anchor::CENTER_LEFT,
                Transform::from_xyz(-WIDTH / 2.0, 0.0, 0.01),
            )],
        ));
    }
}
