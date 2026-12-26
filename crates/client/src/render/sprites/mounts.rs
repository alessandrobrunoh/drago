//! Animals left on the ground. In the saddle they are drawn with their rider, as
//! one picture: see [`super::animate`].

use bevy::{prelude::*, sprite::Anchor};

use super::{IDLE_FRAME, Shadow, clips::MOUNT_VIEW, sector, view};
use crate::{
    actors::{Facing, Position},
    mounts::Parked,
    render::{
        atlas::{Atlas, Frame, Sheet, set_frame},
        frames, standing,
    },
    world::grid::Map,
};

/// Frames of an animal without its rider.
const ALONE: usize = 6;

/// How an animal waits.
#[derive(Component)]
pub(super) struct Waiting {
    strip: &'static [Frame; 5 * MOUNT_VIEW],
    sector: usize,
    clock: f32,
}

pub(super) fn dress_animals(
    mut commands: Commands,
    atlas: Res<Atlas>,
    map: Res<Map>,
    animals: Query<(Entity, &Parked, &Position, &Facing), Without<Waiting>>,
) {
    for (entity, parked, at, facing) in &animals {
        let Some(strip) = frames::mount(parked.0) else {
            continue;
        };
        let mut place = standing(&map, at.0);
        // Its player gets off in front of it.
        place.translation.z -= 0.05;
        commands
            .entity(entity)
            .insert((
                Waiting {
                    strip,
                    sector: sector(facing.0.to_angle()),
                    clock: 0.0,
                },
                atlas.sprite(Sheet::Mounts, &strip[0]),
                place,
            ))
            .with_child((
                Shadow,
                atlas.sprite(Sheet::Environment, &frames::SHADOW_LARGE[0][0]),
            ));
    }
}

pub(super) fn animate_animals(
    time: Res<Time>,
    mut animals: Query<(&mut Waiting, &mut Sprite, &mut Anchor)>,
) {
    for (mut waiting, mut sprite, mut anchor) in &mut animals {
        waiting.clock += time.delta_secs();
        let index = (waiting.clock / IDLE_FRAME) as usize % ALONE;
        let (view, flip_x) = view(waiting.sector);
        let frame = &waiting.strip[view * MOUNT_VIEW + index];
        set_frame(&mut sprite, &mut anchor, frame, flip_x);
    }
}
