//! What somebody cannot do, seen on them: stars for who is stunned, a closed
//! mouth for who is silenced, a mark for who has been called out, thorns at the
//! feet of who is held. And the skin of the shields.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::brush::{Brush, around, chance, level, swell};
use crate::{
    actors::ActorKind,
    combat::{damage::Dead, definition::Look, status::Statuses},
    mounts::Riding,
    render::{
        Drawn,
        dungeons::Unseen,
        scene::{
            effects::{Canvas, Dab, across, forms::Form, strokes::Stroke},
            pixels_of_height, view_direction,
        },
        sprites::{half_width, height},
    },
    world::grid::Map,
};

type Afflicted = (
    &'static Drawn,
    &'static ActorKind,
    &'static Statuses,
    Has<Riding>,
);

/// Metres over the head, to leave room for the name and the bars.
const ABOVE: f32 = 0.62;

pub(super) fn show_states(
    (map, time): (Res<Map>, Res<Time>),
    mut canvas: ResMut<Canvas>,
    people: Query<Afflicted, (Without<Dead>, Without<Unseen>)>,
) {
    let mut brush = Brush {
        canvas: &mut canvas,
        map: &map,
        now: time.elapsed_secs(),
    };
    for (drawn, kind, statuses, is_riding) in &people {
        let feet = brush.stand(drawn.0);
        if !brush.canvas.sees(feet, 4.0) {
            continue;
        }
        let tall = height(*kind, is_riding) / pixels_of_height();
        let wide = half_width(*kind, is_riding) / crate::render::scene::PIXELS;
        let head = feet + Vec3::Y * tall;
        if statuses.is_stunned() {
            stars(&mut brush, head, 0.3 + wide * 0.7);
        }
        if statuses.is_rooted() {
            thorns(&mut brush, drawn.0, 0.35 + wide * 0.8);
        }
        let signs = [
            (statuses.is_silenced(), Stroke::Muted, Look::Arcane),
            // The author of a taunt is not replicated.
            (
                statuses.iter().any(|status| status.def.taunt),
                Stroke::Shout,
                Look::Rage,
            ),
        ];
        let count = signs.iter().filter(|(is_on, ..)| *is_on).count();
        let shown = signs.into_iter().filter(|(is_on, ..)| *is_on);
        for (slot, (_, stroke, look)) in shown.enumerate() {
            let aside = (slot as f32 - (count as f32 - 1.0) / 2.0) * 0.6;
            let hop = 0.05 * (brush.now * 5.0).sin();
            let lift = if statuses.is_stunned() { 0.45 } else { 0.0 };
            let at = head + Vec3::Y * (ABOVE + 0.35 + lift + hop) + across() * aside;
            brush.face(Dab::new(Stroke::Disc, Look::Dark), at, 0.33, 0.0);
            // In front of its own back, which is larger.
            let front = at - view_direction() * 0.2;
            brush.face(Dab::new(stroke, look), front, 0.27, 0.0);
        }
        if statuses.shield() > 0.0 {
            let half = (tall * 0.62).max(wide * 1.3);
            // Not strong: a whole group can have one at the same time.
            let breath = 0.6 + 0.1 * (brush.now * 2.4).sin();
            let dab = Dab::new(Stroke::Bubble, Look::Frost)
                .seed(chance(drawn.0.x as usize, 0.3))
                .alpha(breath);
            brush.face(dab, feet + Vec3::Y * tall * 0.5, half, 0.0);
        }
    }
}

/// Three stars that chase each other around the head.
fn stars(brush: &mut Brush, head: Vec3, far: f32) {
    let middle = head + Vec3::Y * 0.3;
    let now = brush.now;
    for (index, way) in around(3, now * 4.2) {
        let at = middle + level(way) * far;
        let points: Vec<Vec3> = (0..=5)
            .map(|step| {
                let back = Vec2::from_angle((step as f32 - 5.0) * 0.24).rotate(way);
                middle + level(back) * far
            })
            .collect();
        let tail = Dab::new(Stroke::Wisp, Look::Light).alpha(0.7);
        brush.canvas.ribbon(tail, &points, |_| 0.1);
        let star = Dab::new(Stroke::Star, Look::Light);
        brush.face(star, at, 0.32, now * 2.0 + index as f32);
    }
}

/// Dark thorns that hold the feet.
fn thorns(brush: &mut Brush, ground: Vec2, far: f32) {
    for (index, way) in around(7, 0.4) {
        let own = chance(index, 0.6);
        let place = ground + way * far * (0.95 + 0.2 * own);
        let size = Vec3::new(0.34, 0.5 + 0.25 * own, 0.34);
        brush.sprout((Form::Spike, Look::Leaf), place, -way * 0.6, size, 1.0);
    }
    let pulse = (brush.now * 0.8).fract();
    let ring = Dab::new(Stroke::Ring, Look::Leaf)
        .age(1.0 - pulse)
        .alpha(0.55 * swell(pulse, 0.3, 0.3));
    brush.lay(ring, ground, far * 1.7, pulse * TAU);
}
