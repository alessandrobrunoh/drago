//! Animals left on the ground. In the saddle they are drawn with their rider, as
//! one picture: see [`super::animate`].

use bevy::{ecs::system::SystemParam, prelude::*, sprite::Anchor};

use super::{IDLE_FRAME, Shadow, clips::MOUNT_VIEW, sector, view};
use crate::{
    actors::{Facing, Position},
    combat::{fight::InCombat, status::Statuses},
    input::Pointer,
    mounts::{Calling, Near, Parked},
    online::LocalPlayer,
    render::{
        atlas::{Atlas, Frame, Sheet, set_color, set_frame},
        frames,
        scene::people::Solid,
        snapped, standing,
    },
    state::AppState,
    world::{grid::Map, iso::LAYER_LABEL},
};

/// Frames of an animal without its rider.
const ALONE: usize = 6;
/// Pixels around an animal that still count as pointing at it.
const LOOSE: f32 = 3.0;
/// Pixels from the ground to the sign, at least: its player gets off right there
/// and has a bar over the head.
const SIGN_RISE: f32 = 48.0;
/// Seconds the sign takes to go up and down by one pixel.
const SIGN_SWAY: f32 = 1.2;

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
    mut animals: Query<(&mut Waiting, &mut Sprite, &mut Anchor, Has<Solid>)>,
) {
    for (mut waiting, mut sprite, mut anchor, is_solid) in &mut animals {
        // Its body is in the scene under this one.
        let alpha = if is_solid { 0.0 } else { 1.0 };
        set_color(&mut sprite, Color::WHITE.with_alpha(alpha));
        waiting.clock += time.delta_secs();
        let index = (waiting.clock / IDLE_FRAME) as usize % ALONE;
        let (view, flip_x) = view(waiting.sector);
        let frame = &waiting.strip[view * MOUNT_VIEW + index];
        set_frame(&mut sprite, &mut anchor, frame, flip_x);
    }
}

/// The animal that the player left nearby, and can get on again.
#[derive(SystemParam)]
pub struct OwnAnimal<'w, 's> {
    map: Res<'w, Map>,
    player: Query<'w, 's, &'static Near, With<LocalPlayer>>,
    animals: Query<'w, 's, (&'static Parked, &'static Position, &'static Facing)>,
}

impl OwnAnimal<'_, '_> {
    /// Nobody else has an animal on the same exact point.
    fn find(&self) -> Option<(&Parked, &Position, &Facing)> {
        let near = self.player.single().ok()?;
        self.animals.iter().find(|(_, at, _)| at.0 == near.0)
    }

    /// Area of its picture.
    fn body(&self) -> Option<Rect> {
        let (parked, at, facing) = self.find()?;
        let (view, flip_x) = view(sector(facing.0.to_angle()));
        let feet = snapped(&self.map, at.0);
        let body = frames::mount(parked.0)?[view * MOUNT_VIEW].bounds(feet);
        Some(if flip_x {
            let mirrored = |x: f32| 2.0 * feet.x - x;
            Rect::new(
                mirrored(body.max.x),
                body.min.y,
                mirrored(body.min.x),
                body.max.y,
            )
        } else {
            body
        })
    }

    /// Where the tail of its sign goes.
    fn sign(&self) -> Option<Vec2> {
        let (_, at, _) = self.find()?;
        let body = self.body()?;
        let feet = snapped(&self.map, at.0);
        let top = (body.max.y + 4.0).max(feet.y + SIGN_RISE);
        Some(Vec2::new(body.center().x.round(), top))
    }

    /// Whether the animal, or the sign over it, is under the mouse.
    pub fn is_under(&self, mouse: Vec2) -> bool {
        let is_on_body = self
            .body()
            .is_some_and(|body| body.inflate(LOOSE).contains(mouse));
        is_on_body
            || self
                .sign()
                .is_some_and(|at| frames::MOUNT_SIGN[0][0].bounds(at).contains(mouse))
    }
}

/// Tells the player that a click gets on the animal.
#[derive(Component)]
pub(super) struct Sign;

pub(super) fn show_sign(
    mut commands: Commands,
    time: Res<Time>,
    atlas: Res<Atlas>,
    pointer: Res<Pointer>,
    animal: OwnAnimal,
    player: Single<(&Statuses, Has<InCombat>, Has<Calling>), With<LocalPlayer>>,
    mut signs: Query<(Entity, &mut Transform, &mut Sprite, &mut Anchor), With<Sign>>,
) {
    let (statuses, is_fighting, is_calling) = *player;
    // While the animal is called, the bar over the spells tells the rest.
    let Some(mut place) = animal.sign().filter(|_| !is_calling) else {
        for (sign, ..) in &signs {
            commands.entity(sign).despawn();
        }
        return;
    };
    let is_high = time.elapsed_secs() % (2.0 * SIGN_SWAY) > SIGN_SWAY;
    place.y += f32::from(is_high);
    let state = if is_fighting || statuses.is_stunned() {
        2
    } else {
        usize::from(pointer.is_on_animal)
    };
    let frame = &frames::MOUNT_SIGN[0][state];
    let place = place.extend(LAYER_LABEL);
    if let Ok((_, mut transform, mut sprite, mut anchor)) = signs.single_mut() {
        transform.set_if_neq(Transform::from_translation(place));
        set_frame(&mut sprite, &mut anchor, frame, false);
    } else {
        commands.spawn((
            Sign,
            atlas.sprite(Sheet::Effects, frame),
            Transform::from_translation(place),
            DespawnOnExit(AppState::Playing),
        ));
    }
}
