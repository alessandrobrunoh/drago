//! Spells of the runic weapons. The shape of what is seen belongs to the spell,
//! and what it is made of to the rune: fire, stone, light or arcane, and plain
//! steel when there is none.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::{
    brush::{AWAY, Blade, Brush, CHEST, around, chance, level, look_of, scattered, swell},
    live::{embers, fire_pool},
    stage::Stage,
    swarm::Mote,
};
use crate::{
    combat::{
        cast::{ActiveSpell, step_area},
        definition::{Look, Shape},
        shapes::Area,
        spells::SpellId,
    },
    items::catalog::Rune,
    render::scene::{
        effects::{Dab, forms::Form, strokes::Stroke, upwards},
        view_direction,
    },
};

/// The look of a runic spell. Without a rune the light of a staff has no colour
/// yet.
fn look_with(rune: Option<Rune>) -> Look {
    rune.map_or(Look::Slash, look_of)
}

/// What rises from the ground under a blow: the colour of the rune, or plain
/// dust.
fn earth(look: Look) -> Look {
    if look == Look::Slash {
        Look::Stone
    } else {
        look
    }
}

/// Where the symbol of a rune goes in an area.
pub(super) fn middle(area: &Area) -> Vec2 {
    let ahead = match area.shape {
        Shape::Line { length, .. } | Shape::Path { length, .. } => length * 0.5,
        Shape::Cone { length, .. } => length * 0.6,
        _ => 0.0,
    };
    area.origin + area.direction * ahead
}

/// Half of the size of that symbol.
pub(super) fn sign_size(shape: Shape) -> f32 {
    match shape {
        Shape::Circle { radius } => (radius * 0.5).max(0.4),
        Shape::Line { width, .. } | Shape::Path { width, .. } => width * 0.4,
        Shape::Cone { length, .. } => length * 0.2,
        Shape::Wall { .. } => 0.9,
        Shape::Unit | Shape::Contact => 0.5,
    }
}

/// What stays as long as the spell. Not even one of them can be left without a
/// picture: whoever stands inside has to know why it hurts, or why it heals.
pub(super) fn lasting(brush: &mut Brush, active: &ActiveSpell, caster: Vec2) -> bool {
    let def = active.spell.runic_def(active.rune);
    let Some(step) = def.steps.first() else {
        return false;
    };
    let (time, rune) = (active.elapsed, active.rune);
    let look = look_with(rune);
    let area = step_area(def, step, &active.aim, caster, active.aim.point);
    // It goes out at the end instead of vanishing.
    let end = def.area_duration.max(def.duration());
    let left = ((end - time) / 0.4).clamp(0.0, 1.0);
    match (active.spell, area.shape) {
        (SpellId::RunicHalo, Shape::Circle { radius }) => {
            // Who keeps it lit is not counting: the clock is the one of the game.
            halo(brush, look, area.origin, radius, brush.now);
        }
        (SpellId::RunicCircle, Shape::Circle { radius }) => {
            circle(brush, rune, area.origin, radius, time, left);
        }
        (SpellId::RunicSkyRain, Shape::Circle { radius }) => {
            brush.pool(look, area.origin, radius, 0.4 * left);
            sign(brush, rune, area.origin, radius * 0.55, 0.0, time, left);
        }
        (SpellId::RunicBarrier, Shape::Wall { length, .. }) => {
            wall(brush, look, &area, length, time, left);
        }
        (SpellId::RunicTrap, _) => trap(brush, rune, area.origin, time),
        (SpellId::RunicCataclysm, Shape::Line { length, width }) => {
            let trail = def.trail.map_or(0.0, |trail| trail.duration);
            let since = time - step.at;
            if (0.0..trail).contains(&since) {
                let left = ((trail - since) / 0.5).min(1.0);
                scar(brush, look, &area, [length, width], since, left);
            }
        }
        // The blow comes later: before it, something closes on the prey.
        (SpellId::RunicGrip, Shape::Circle { radius }) => {
            cage(brush, look, area.origin, radius, time);
        }
        (SpellId::RunicTidalPull, Shape::Cone { length, angle }) => {
            tide(brush, look, &area, length, angle.to_radians(), time);
        }
        _ => return false,
    }
    true
}

fn sign(
    brush: &mut Brush,
    rune: Option<Rune>,
    at: Vec2,
    half: f32,
    turn: f32,
    time: f32,
    left: f32,
) {
    if let Some(rune) = rune {
        let dab = Dab::new(Stroke::Sigil, look_of(rune))
            .age(0.3 + time)
            .alpha(0.75 * left);
        brush.sigil(rune, at, half, turn, dab);
    }
}

/// It goes around who keeps it lit, so it is not confused with a circle that
/// somebody left there.
fn halo(brush: &mut Brush, look: Look, center: Vec2, radius: f32, now: f32) {
    match look {
        Look::Fire => {
            for (index, way) in around(11, now * 0.9) {
                let tall = 0.62 + 0.22 * (now * 7.0 + index as f32 * 1.9).sin();
                let foot = brush.stand(center + way * radius * 0.96);
                brush.flame(look, foot, tall, chance(index, 0.4), 0.12);
            }
            embers(brush, look, center, radius, now, 0.7);
        }
        Look::Stone => {
            for (index, way) in around(9, now * 0.45) {
                let own = chance(index, 0.3);
                let up = 0.35 + 0.35 * own + 0.1 * (now * 2.0 + index as f32 * 1.3).sin();
                let place = center + way * radius * (0.95 - 0.07 * own);
                let at = brush.stand(place) + Vec3::Y * up;
                let turn = Quat::from_rotation_y(now + index as f32)
                    * Quat::from_rotation_x(now * 0.7 + own * 5.0);
                let place = Transform::from_translation(at)
                    .with_rotation(turn)
                    .with_scale(Vec3::splat(0.26 + 0.24 * own));
                brush.solid(Form::Rock, look, place, 0.0);
            }
        }
        Look::Arcane => {
            for (index, way) in around(3, now * 1.1) {
                let up = 0.65 + 0.12 * (now * 2.4 + index as f32 * 2.0).sin();
                let place = |way: Vec2| center + way * radius * 0.95;
                let at = brush.stand(place(way)) + Vec3::Y * up;
                let points: Vec<Vec3> = (0..=6)
                    .map(|step| {
                        let back = Vec2::from_angle((step as f32 - 6.0) * 0.13).rotate(way);
                        brush.stand(place(back)) + Vec3::Y * up
                    })
                    .collect();
                let dab = Dab::new(Stroke::Wisp, look).seed(index as f32 * 0.3);
                brush.canvas.ribbon(dab, &points, |_| 0.24);
                let crystal = Transform::from_translation(at)
                    .with_rotation(Quat::from_rotation_y(now * 2.0))
                    .with_scale(Vec3::splat(0.75));
                brush.solid(Form::Crystal, look, crystal, 0.0);
            }
            for (index, way) in around(10, -now * 0.25) {
                let dab = Dab::new(Stroke::Glyph, look)
                    .seed(chance(index, 0.9))
                    .alpha(0.8);
                let turn = (-way).to_angle() - AWAY.to_angle();
                brush.lay(dab, center + way * radius * 0.82, 0.24, turn);
            }
        }
        // A ring of light, made of arcs that chase each other.
        _ => {
            let middle = brush.stand(center) + Vec3::Y * 0.22;
            for (_, way) in around(3, now * 0.8) {
                let dab = Dab::new(Stroke::Cut, look)
                    .seed(way.x * 0.1)
                    .age(0.42)
                    .alpha(0.8);
                let ways = [level(way), level(way.perp())];
                let reach = [radius * 0.86, radius];
                brush.canvas.sweep(dab, middle, ways, [0.0, 1.8], reach);
            }
            if look == Look::Light {
                for (index, way) in around(6, -now * 0.3) {
                    let foot = brush.stand(center + way * radius * 0.93);
                    let shimmer = 0.4 + 0.2 * (now * 2.6 + index as f32 * 2.0).sin();
                    brush.beam(look, foot, 0.22, 1.7, shimmer);
                }
                embers(brush, look, center, radius, now, 0.8);
            }
        }
    }
}

fn circle(brush: &mut Brush, rune: Option<Rune>, center: Vec2, radius: f32, time: f32, left: f32) {
    let look = look_with(rune);
    let grown = (time * 4.0).min(1.0) * left;
    match look {
        Look::Fire => {
            fire_pool(brush, center, radius, time, left);
            sign(brush, rune, center, radius * 0.5, 0.0, time, left);
        }
        // Slabs that lean over who is inside, like the fingers of a hand.
        Look::Stone => {
            let dab = Dab::new(Stroke::Crack, look).seed(center.x * 0.31);
            brush.lay(dab.age(0.3 * grown).alpha(left), center, radius, 0.0);
            sign(brush, rune, center, radius * 0.5, 0.0, time, left);
            for (index, way) in around(9, center.y) {
                let own = chance(index, 0.7);
                let up = ((time - own * 0.25) * 5.0).clamp(0.0, 1.0) * left;
                let up = 1.0 - (1.0 - up).powi(3);
                let size = Vec3::new(0.85 + 0.3 * own, 0.8 + 0.6 * own, 0.85);
                let place = center + way * radius * 0.9;
                brush.sprout((Form::Slab, look), place, -way * 0.38, size, up);
            }
        }
        Look::Light => {
            brush.pool(look, center, radius, 0.45 * grown);
            sign(brush, rune, center, radius * 0.8, time * 0.35, time, left);
            for (index, way) in around(8, time * 0.35) {
                let foot = brush.stand(center + way * radius * 0.92);
                let shimmer = 0.5 + 0.2 * (time * 3.0 + index as f32 * 2.1).sin();
                brush.beam(look, foot, 0.26, 2.1 * grown, shimmer * left);
            }
            embers(brush, look, center, radius, time, left);
        }
        Look::Arcane => {
            brush.pool(look, center, radius, 0.45 * grown);
            sign(brush, rune, center, radius * 0.72, -time * 0.5, time, left);
            for (index, way) in around(5, time * 0.7) {
                let up = 0.75 + 0.14 * (time * 2.3 + index as f32 * 1.7).sin();
                let at = brush.stand(center + way * radius * 0.9) + Vec3::Y * up * grown;
                let place = Transform::from_translation(at)
                    .with_rotation(Quat::from_rotation_y(time * 1.6 + index as f32))
                    .with_scale(Vec3::splat(0.95 * grown));
                brush.solid(Form::Crystal, look, place, 0.0);
            }
            embers(brush, look, center, radius, time, left);
        }
        _ => {
            brush.pool(look, center, radius, 0.5 * grown);
            embers(brush, look, center, radius, time, left);
        }
    }
}

/// Flames, slabs that nobody can walk through, a curtain of light or a fence of
/// crystals.
fn wall(brush: &mut Brush, look: Look, area: &Area, length: f32, time: f32, left: f32) {
    let aside = area.direction.perp();
    let place = |share: f32| area.origin + aside * length * share;
    // It opens from the middle.
    let grown = |share: f32| {
        let part = ((time - share.abs() * 0.22) * 6.0).clamp(0.0, 1.0);
        (1.0 - (1.0 - part).powi(3)) * left
    };
    let posts = |count: usize| {
        (0..count).map(move |index| (index, (index as f32 + 0.5) / count as f32 - 0.5))
    };
    match look {
        Look::Stone => {
            for (index, share) in posts(9) {
                let own = chance(index, 0.2);
                let size = Vec3::new(1.0, 1.35 + 0.45 * own, 1.1);
                // Flat along the wall, each one a little on its own.
                let lean = area.direction * (0.05 + 0.12 * own);
                let lean = Vec2::from_angle((own - 0.5) * 0.35).rotate(lean);
                brush.sprout((Form::Slab, look), place(share), lean, size, grown(share));
            }
            for (index, share) in posts(8) {
                let side = if index % 2 == 0 { 0.38 } else { -0.38 };
                let at = place(share) + area.direction * side;
                let foot = brush.stand(at) + Vec3::Y * 0.08;
                let place = Transform::from_translation(foot)
                    .with_rotation(Quat::from_rotation_y(index as f32 * 1.9))
                    .with_scale(Vec3::splat(
                        (0.22 + 0.2 * chance(index, 0.5)) * grown(share),
                    ));
                brush.solid(Form::Rock, look, place, 0.0);
            }
        }
        Look::Light => {
            // Apart from each other: one over the other they are only a blur.
            for (index, share) in posts(7) {
                let foot = brush.stand(place(share));
                let shimmer = 0.75 + 0.15 * (time * 4.0 + index as f32 * 1.7).sin();
                let tall = 2.1 + 0.6 * (index % 2) as f32;
                brush.beam(look, foot, 0.27, tall * grown(share), shimmer * left);
            }
            let ends = [place(-0.5), place(0.5)].map(|at| brush.stand(at) + Vec3::Y * 0.12);
            let edge = Dab::new(Stroke::Needle, look).alpha(left).pull(0.2);
            brush.canvas.streak(edge, ends[0], ends[1], 0.12);
            for (index, share) in posts(6) {
                let part = (time * 0.5 + chance(index, 0.4)).fract();
                let at = brush.stand(place(share)) + Vec3::Y * (2.1 * (1.0 - part));
                let dab = Dab::new(Stroke::Feather, look).alpha(swell(part, 0.2, 0.3) * left);
                brush.face(dab, at, 0.18, (time * 2.0 + index as f32).sin() * 0.7);
            }
        }
        Look::Arcane => {
            for (index, share) in posts(7) {
                let own = chance(index, 0.6);
                let up = grown(share);
                let hover = 0.95 + 0.08 * (time * 2.5 + index as f32 * 1.4).sin();
                let at = brush.stand(place(share)) + Vec3::Y * hover * up;
                let crystal = Transform::from_translation(at)
                    .with_rotation(Quat::from_rotation_y(time * 0.8 + own * 6.0))
                    .with_scale(Vec3::new(1.15, 1.7 + 0.3 * own, 1.15) * up);
                brush.solid(Form::Crystal, look, crystal, 0.0);
            }
            // Between one and the next, threads that never stay still.
            for level in 0..3 {
                let up = Vec3::Y * (0.45 + 0.45 * level as f32);
                let ends = [place(-0.45), place(0.45)].map(|at| brush.stand(at) + up);
                let dab = Dab::new(Stroke::Bolt, look)
                    .seed(level as f32 * 0.31)
                    .alpha(0.6 * left * grown(0.5));
                brush.canvas.ribbon(dab, &ends, |_| 0.26);
            }
        }
        look => {
            for (index, share) in posts(15) {
                let own = chance(index, 0.8);
                let beat = time * (1.0 + 0.4 * own) + own;
                let wave = 0.8 + 0.25 * (beat * 6.0).sin();
                let side = area.direction * (own - 0.5) * 0.35;
                let foot = brush.stand(place(share) + side);
                let tall = (1.2 + 0.55 * own) * wave * grown(share);
                brush.flame(look, foot, tall, own, 0.08);
            }
        }
    }
}

/// Iron jaws, open on the ground, with their rune between the teeth.
fn trap(brush: &mut Brush, rune: Option<Rune>, at: Vec2, time: f32) {
    let foot = brush.stand(at) + Vec3::Y * 0.03;
    let grown = (time * 6.0).min(1.0);
    for turn in [0.0, TAU / 2.0] {
        let place = Transform::from_translation(foot)
            .with_rotation(Quat::from_rotation_y(turn + 0.5))
            .with_scale(Vec3::splat(1.05 * grown));
        brush.solid(Form::Jaw, Look::Slash, place, 0.0);
    }
    let pulse = 0.75 + 0.25 * (time * 3.0).sin();
    sign(brush, rune, at, 0.36, 0.0, time, pulse);
}

/// What a cataclysm leaves behind it. Whoever walks there has to be seen, so
/// what is tall stays on the two sides.
fn scar(
    brush: &mut Brush,
    look: Look,
    area: &Area,
    [length, width]: [f32; 2],
    time: f32,
    left: f32,
) {
    let (way, aside) = (area.direction, area.direction.perp());
    let place = |along: f32, side: f32| area.origin + way * length * along + aside * width * side;
    let flat = |brush: &mut Brush, alpha: f32| {
        let dab = Dab::new(Stroke::Strip, look).alpha(alpha * left).pull(0.1);
        let half = Vec2::new(width, length) * 0.5;
        brush
            .canvas
            .carpet(dab, brush.map, place(0.5, 0.0), half, way);
    };
    let open = |brush: &mut Brush| {
        let count = (length / width).round() as usize;
        for part in 0..count {
            let dab = Dab::new(Stroke::Crack, look)
                .seed(0.17 * part as f32 + area.origin.x)
                .age(0.3)
                .alpha(left);
            let along = (part as f32 + 0.5) / count as f32;
            brush.lay(dab, place(along, 0.0), width * 0.5, part as f32 * 1.7);
        }
    };
    match look {
        // The ground is open and burns.
        Look::Fire => {
            flat(brush, 0.6);
            open(brush);
            for index in 0..8 {
                let beat = time * 1.1 + chance(index, 0.1);
                let own = chance(index + beat as usize * 5, 0.5);
                let side = if index % 2 == 0 { 0.46 } else { -0.46 };
                let foot = brush.stand(place((index as f32 + 0.5) / 8.0, side));
                let part = beat.fract();
                let tall = (0.9 + 0.5 * own) * (0.4 + swell(part, 0.3, 0.5)) * left;
                brush.flame(look, foot, tall, own, part * 0.8);
            }
        }
        Look::Stone => {
            open(brush);
            for index in 0..8 {
                let own = chance(index, 0.3);
                let side: f32 = if index % 2 == 0 { 0.46 } else { -0.46 };
                let at = place((index as f32 + 0.5) / 8.0, side);
                let size = Vec3::new(0.9, 0.5 + 0.4 * own, 0.9);
                let lean = aside * side.signum() * 0.45;
                brush.sprout((Form::Slab, look), at, lean, size, left);
            }
        }
        Look::Arcane => {
            // Crystals on both sides, and what flows between them.
            for index in 0..8 {
                let own = chance(index, 0.3);
                let side: f32 = if index % 2 == 0 { 0.48 } else { -0.48 };
                let along = ((index / 2) as f32 + 0.5) / 4.0;
                let up = ((time - along * 0.25) * 4.0).clamp(0.0, 1.0) * left;
                let size = Vec3::new(0.85, 0.75 + 0.35 * own, 0.85);
                let lean = aside * side.signum() * 0.3;
                brush.sprout((Form::Cluster, look), place(along, side), lean, size, up);
            }
            for index in 0..4 {
                let part = (time * 0.75 + chance(index, 0.9)).fract();
                let side = (chance(index, 0.2) - 0.5) * 0.75;
                let at = |along: f32| place(along, side);
                let up = Vec3::Y * (0.12 + 0.3 * chance(index, 0.4));
                let from = brush.stand(at((part - 0.22).max(0.0))) + up;
                let to = brush.stand(at(part)) + up;
                brush.tail(look, from, to, 0.12, swell(part, 0.15, 0.25) * left);
            }
            flat(brush, 0.45);
        }
        _ => {
            flat(brush, 0.5);
            for index in 0..6 {
                let own = chance(index, 0.3);
                let side = if index % 2 == 0 { 0.46 } else { -0.46 };
                let foot = brush.stand(place((index as f32 + 0.5) / 6.0, side));
                let shimmer = 0.45 + 0.25 * (time * 3.0 + own * 9.0).sin();
                brush.beam(look, foot, 0.28, 1.9 + 0.5 * own, shimmer * left);
            }
            for along in [0.25, 0.75] {
                embers(
                    brush,
                    look,
                    place(along, 0.0),
                    width * 0.5,
                    time + along,
                    left,
                );
            }
        }
    }
}

/// Something comes out all around and closes on who is in the middle.
fn cage(brush: &mut Brush, look: Look, center: Vec2, radius: f32, time: f32) {
    const CLOSE: f32 = 0.3;
    let part = (time / CLOSE).min(1.0);
    let far = radius * (1.0 - 0.42 * part * part);
    let up = (part * 2.5).min(1.0);
    for (index, way) in around(10, part * 0.5) {
        let place = center + way * far;
        let own = chance(index, 0.4);
        match look {
            Look::Stone | Look::Arcane => {
                let form = if look == Look::Stone {
                    Form::Spike
                } else {
                    Form::Cluster
                };
                let size = Vec3::new(0.8, 1.5 + 0.4 * own, 0.8);
                brush.sprout((form, look), place, -way * (0.25 + 0.4 * part), size, up);
            }
            Look::Fire => {
                let foot = brush.stand(place);
                brush.flame(look, foot, 1.5 * up + 0.3 * own, own, 0.1);
            }
            _ => {
                let foot = brush.stand(place);
                brush.beam(look, foot, 0.3, 2.8 * up, 0.85);
            }
        }
    }
    let ring = Dab::new(Stroke::Ring, look).age(1.0 - part * 0.8);
    brush.lay(ring.alpha(0.8), center, radius, 0.0);
}

/// What is far runs towards the caster before the blow.
fn tide(brush: &mut Brush, look: Look, area: &Area, length: f32, angle: f32, time: f32) {
    let part = (time / 0.32).min(1.0);
    if part >= 1.0 {
        return;
    }
    for index in 0..13 {
        let share = (index as f32 + 0.5) / 13.0 - 0.5;
        let way = Vec2::from_angle(share * angle).rotate(area.direction);
        let own = 0.8 + 0.2 * chance(index, 0.3);
        // They bend while they come, like water.
        let point = |part: f32| {
            let far = length * own * (1.0 - part * 0.72);
            let bend = Vec2::from_angle((1.0 - part) * 0.5).rotate(way);
            area.origin + bend * far
        };
        let up = Vec3::Y * (0.25 + 0.5 * chance(index, 0.8));
        let points: Vec<Vec3> = (0..=5)
            .map(|step| {
                let back = part - 0.45 * (1.0 - step as f32 / 5.0);
                brush.stand(point(back.max(0.0))) + up
            })
            .collect();
        let dab = Dab::new(Stroke::Wisp, look)
            .seed(chance(index, 0.6))
            .alpha(swell(part, 0.2, 0.2));
        brush.canvas.ribbon(dab, &points, |_| 0.27);
        if look == Look::Stone && index % 2 == 0 {
            let place = Transform::from_translation(points[5])
                .with_rotation(Quat::from_rotation_x(time * 20.0 + share * 9.0))
                .with_scale(Vec3::splat(0.34));
            brush.solid(Form::Rock, look, place, 0.0);
        }
    }
}

/// Goes over the ground from the caster to the end: one row after the other
/// comes out and goes back.
fn sweep(stage: &mut Stage, look: Look, area: &Area, [length, width]: [f32; 2], life: f32) {
    let area = *area;
    let seed = area.origin.x + area.origin.y;
    stage.act(area.origin, life, move |brush, at, part| {
        // Few and large.
        let rows = (length * 1.1).ceil() as usize;
        let lanes = (width * 1.15).ceil() as usize;
        for row in 0..rows {
            let share = (row as f32 + 0.5) / rows as f32;
            // Each row starts when the front reaches it.
            let own = (part - share * 0.5) / 0.5;
            for lane in 0..lanes {
                let dice = chance(row * 7 + lane, seed);
                let side = ((lane as f32 + 0.5) / lanes as f32 - 0.5) * width;
                let place = at
                    + area.direction * (length * share + (dice - 0.5) * 0.4)
                    + area.direction.perp() * side;
                let size = 0.8 + 0.4 * share;
                brush.eruption(look, place, area.direction * 0.45, size, (dice, own));
            }
        }
    });
}

/// Opens the ground of a line: a flash as large as the area, then few large
/// pieces on its two sides. The middle is free as soon as the flash is gone.
fn rend(stage: &mut Stage, look: Look, area: &Area, [length, width]: [f32; 2], life: f32) {
    const PIECES: usize = 5;
    let area = *area;
    let seed = area.origin.x + area.origin.y;
    stage.act(area.origin, life, move |brush, at, part| {
        let (way, aside) = (area.direction, area.direction.perp());
        let flash = 1.0 - part / 0.4;
        if flash > 0.0 {
            let dab = Dab::new(Stroke::Strip, look).alpha(0.6 * flash).pull(0.1);
            let half = Vec2::new(width, length) * 0.5;
            brush
                .canvas
                .carpet(dab, brush.map, at + way * length * 0.5, half, way);
        }
        for index in 0..PIECES * 2 {
            let share = ((index / 2) as f32 + 0.5) / PIECES as f32;
            let side: f32 = if index % 2 == 0 { 0.48 } else { -0.48 };
            // Each pair starts when the front reaches it.
            let own = (part - share * 0.35) / 0.65;
            let place = at + way * length * share + aside * width * side;
            let lean = aside * side.signum() * 0.5;
            brush.eruption(look, place, lean, 1.15, (chance(index, seed), own));
        }
    });
}

/// The front of a wave: a crest that runs ahead, as wide as the area.
fn crest(stage: &mut Stage, look: Look, area: &Area, [length, width]: [f32; 2], life: f32) {
    let way = area.direction;
    stage.act(area.origin, life, move |brush, at, part| {
        let far = length * (1.0 - (1.0 - part).powf(1.6));
        let left = ((1.0 - part) * 2.0).min(1.0);
        // The arc is as wide as the area, and turned ahead.
        let reach = width * 0.72;
        let heart = brush.stand(at + way * (far - reach * 0.75)) + Vec3::Y * 0.45;
        let dab = Dab::new(Stroke::Cut, look).age(0.3).alpha(left).pull(0.5);
        let ways = [level(way), level(way.perp())];
        let reach = [reach * 0.3, reach];
        brush.canvas.sweep(dab, heart, ways, [-0.95, 0.95], reach);
    });
}

/// The way of who ran through others with a blade.
fn dash_trail(stage: &mut Stage, look: Look, area: &Area, length: f32, life: f32) {
    let way = area.direction;
    stage.act(area.origin, life, move |brush, at, part| {
        let head = (part * 4.0).min(1.0);
        let tail = ((part - 0.3) / 0.7).max(0.0);
        let points: Vec<Vec3> = (0..=6)
            .map(|step| {
                let share = tail + (head - tail) * step as f32 / 6.0;
                brush.stand(at + way * length * share) + Vec3::Y * CHEST * 0.7
            })
            .collect();
        let dab = Dab::new(Stroke::Wisp, look).alpha(1.0 - part);
        brush.canvas.ribbon(dab, &points, |_| 0.55);
    });
}

/// A step of a runic spell. `beat` counts the ones that came just before. False
/// when it is drawn like those of the others.
pub(super) fn step(
    stage: &mut Stage,
    spell: SpellId,
    rune: Option<Rune>,
    area: &Area,
    (caster, target): (Entity, Vec2),
    beat: usize,
) -> bool {
    if !spell.is_runic() {
        return false;
    }
    let look = look_with(rune);
    match (spell, area.shape) {
        // Their picture is already there: only what they do each time is new.
        (SpellId::RunicHalo, Shape::Circle { radius }) => {
            for _ in 0..stage.room(2) {
                let point = area.origin + stage.direction() * radius * 0.95;
                let at = stage.stand(point) + Vec3::Y * 0.3;
                stage.throw(look, at, Vec3::Y * 1.6, 0.9);
            }
        }
        (SpellId::RunicCircle, Shape::Circle { radius }) => {
            stage.wave(look, area.origin, radius);
            stage.spray(look, stage.stand(area.origin) + Vec3::Y * 0.3, 9, 3.6);
        }
        (SpellId::RunicSkyRain, _) => {
            for _ in 0..stage.room(3) {
                let point = stage.point_in(area);
                let at = stage.stand(point) + Vec3::Y * 0.15;
                stage.spray(look, at, 1, 3.0);
            }
            if look == Look::Slash {
                stage.dust(Look::Stone, area.origin, 1.6, 6);
            }
        }
        (SpellId::RunicBarrier, _) => {
            for _ in 0..stage.room(6) {
                let point = stage.point_in(area);
                stage.dust(earth(look), point, 0.5, 1);
            }
        }
        (SpellId::RunicGrip, Shape::Circle { radius }) => {
            // First it closes, then it bursts.
            if beat == 0 {
                stage.dust(earth(look), area.origin, radius * 0.6, 8);
            } else {
                stage.blast(look, area.origin, radius);
            }
        }
        (SpellId::RunicTidalPull, Shape::Cone { length, angle }) => {
            if beat > 0 {
                let blade = Blade::new(area.direction, length * 0.86, angle.to_radians());
                stage.cut(look, caster, area.origin, blade);
                stage.spray(look, stage.chest(middle(area)), 12, 5.0);
            }
        }
        (SpellId::RunicThrust, Shape::Cone { length, .. }) => {
            thrust(stage, look, caster, area, length);
        }
        (_, Shape::Cone { length, angle }) => {
            let blade = Blade::new(area.direction, length, angle.to_radians());
            stage.cut(look, caster, area.origin, blade);
        }
        (SpellId::RunicCataclysm, Shape::Line { length, width }) => {
            crest(stage, look, area, [length, width], 0.28);
            rend(stage, look, area, [length, width], 0.6);
        }
        (SpellId::RunicOverhead, Shape::Line { length, width }) => {
            let way = area.direction;
            stage.act_on(caster, area.origin, 0.32, move |brush, at, part| {
                let middle = brush.stand(at) + Vec3::Y * CHEST * 0.9;
                brush.chop(look, middle, way, length * 0.92, part);
            });
            // The ground splits where the blade falls.
            stage.after(0.1, |stage| {
                sweep(stage, look, area, [length, width * 0.6], 0.5);
                let place = area.origin + way * length * 0.6;
                stage.crack(Look::Stone, place, width * 0.9, 1.1);
                stage.dust(earth(look), place, width * 0.6, 7);
                stage.spray(look, stage.stand(place) + Vec3::Y * 0.2, 9, 5.5);
            });
        }
        (_, Shape::Line { length, width }) => {
            crest(stage, look, area, [length, width], 0.45);
            sweep(stage, look, area, [length, width], 0.6);
            stage.dust(earth(look), area.origin + area.direction, 0.7, 6);
        }
        (SpellId::RunicDance, Shape::Path { length, .. }) => {
            dash_trail(stage, look, area, length, 0.32);
            // Each time the blade comes from the other side, and the last time it
            // strikes harder.
            let end = area.origin + area.direction * length * 0.6;
            let blade = Blade {
                side: if beat.is_multiple_of(2) { 1.0 } else { -1.0 },
                tilt: 0.5,
                ..Blade::new(area.direction, 1.7, 2.6)
            };
            stage.cut(look, caster, end, blade);
            if beat % 3 == 2 {
                stage.flash(look, stage.chest(end), 1.0);
            }
        }
        (_, Shape::Path { length, .. }) => {
            dash_trail(stage, look, area, length, 0.45);
            let share = 1.0 / 6.0;
            for index in 0..6 {
                let place = area.origin + area.direction * length * share * (index as f32 + 0.5);
                stage.after(index as f32 * 0.025, |stage| {
                    stage.spray(look, stage.chest(place), 2, 3.5);
                });
            }
        }
        (SpellId::RunicSpark, Shape::Circle { .. }) => {
            // Small and sharp: it comes down on one point only.
            stage.pillar(look, area.origin, 0.22);
            stage.flash(look, stage.stand(area.origin) + Vec3::Y * 0.4, 0.65);
            stage.wave(look, area.origin, 0.8);
            stage.spray(look, stage.stand(area.origin) + Vec3::Y * 0.3, 7, 4.0);
        }
        (SpellId::RunicTrap, Shape::Circle { radius }) => {
            snap(stage, area.origin);
            stage.blast(look, area.origin, radius);
        }
        (_, Shape::Circle { radius }) => stage.blast(look, area.origin, radius),
        (SpellId::RunicFury, _) => {
            // It lights up from the feet to the head, and never leaves the body.
            stage.gather(look, caster, target);
            stage.act_on(caster, target, 0.7, move |brush, at, part| {
                let feet = brush.stand(at);
                for (index, way) in around(7, part * 3.0) {
                    let foot = feet + level(way) * 0.5;
                    let tall = (1.0 + 0.5 * chance(index, 0.2)) * swell(part, 0.25, 0.5);
                    match look {
                        Look::Light | Look::Slash => {
                            brush.beam(look, foot, 0.16, tall * 1.7, 1.0 - part);
                        }
                        Look::Arcane | Look::Stone => {
                            let place = at + way * 0.65;
                            let seed = (chance(index, 0.4), part);
                            brush.eruption(look, place, way * 0.3, 0.55, seed);
                        }
                        _ => brush.flame(look, foot, tall, chance(index, 0.4), part * 0.7),
                    }
                }
            });
            stage.wave(look, target, 1.3);
            stage.rise(look, target, 8);
        }
        (SpellId::RunicExplosiveArrows, _) => {
            // The arrows of the quiver open over the shoulders and light up.
            stage.act_on(caster, target, 0.75, move |brush, at, part| {
                let middle = brush.stand(at) + Vec3::Y * (1.5 + 0.3 * swell(part, 0.3, 0.4));
                let open = swell(part, 0.25, 0.25);
                for index in 0..5 {
                    let turn = (index as f32 - 2.0) * 0.38 * open;
                    let way = Quat::from_axis_angle(view_direction(), turn) * upwards();
                    let place = Transform::from_translation(middle + way * 0.35)
                        .with_rotation(Quat::from_rotation_arc(Vec3::Z, way))
                        .with_scale(Vec3::splat(0.85 * open));
                    brush.solid(Form::Arrow, look, place, 0.0);
                }
            });
            stage.wave(look, target, 1.2);
        }
        _ => return false,
    }
    true
}

/// A lance of light that goes straight through.
fn thrust(stage: &mut Stage, look: Look, caster: Entity, area: &Area, length: f32) {
    let way = area.direction;
    stage.act_on(caster, area.origin, 0.26, move |brush, at, part| {
        let out = 1.0 - (1.0 - (part * 2.4).min(1.0)).powi(2);
        let hand = brush.stand(at) + Vec3::Y * CHEST;
        let tip = hand + level(way) * length * out;
        let dab = Dab::new(Stroke::Needle, look)
            .alpha(1.0 - part * part)
            .pull(0.4);
        brush.canvas.streak(dab, hand, tip, 0.42);
    });
    let tip = area.origin + way * length * 0.85;
    stage.after(0.08, |stage| {
        stage.flash(look, stage.chest(tip), 0.8);
        stage.spray(look, stage.chest(tip), 7, 5.0);
    });
}

/// The jaws close, with a jump.
fn snap(stage: &mut Stage, ground: Vec2) {
    stage.act(ground, 0.55, |brush, at, part| {
        let shut = (part * 6.0).min(1.0);
        let up = 0.45 * swell(part, 0.2, 0.7);
        let foot = brush.stand(at) + Vec3::Y * up;
        for turn in [0.0, TAU / 2.0] {
            let place = Transform::from_translation(foot)
                .with_rotation(
                    Quat::from_rotation_y(turn + 0.5) * Quat::from_rotation_z(shut * 1.35),
                )
                .with_scale(Vec3::splat(1.2));
            let gone = ((part - 0.6) / 0.4).max(0.0);
            brush.solid(Form::Jaw, Look::Slash, place, gone);
        }
    });
}

/// Who vanishes leaves a column of its rune where it was.
pub(super) fn vanish(stage: &mut Stage, look: Look, from: Vec2) {
    stage.pillar(look, from, 0.45);
    for (index, way) in scattered(stage.room(8)) {
        let at = stage.stand(from + way * 0.4) + Vec3::Y * (0.3 + 1.2 * chance(index, 0.1));
        let mut mote = Mote::new(Stroke::Star, look, at, 0.5);
        mote.velocity = Vec3::Y * 2.2 - level(way) * 0.6;
        mote.size = [0.16, 0.04];
        stage.add_mote(mote);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The four runes make the same spell out of different things.
    #[test]
    fn each_rune_has_a_look_of_its_own() {
        let looks = [Rune::Fire, Rune::Stone, Rune::Holy, Rune::Arcane].map(look_of);
        for (index, look) in looks.iter().enumerate() {
            assert!(!looks[index + 1..].contains(look));
        }
    }
}
