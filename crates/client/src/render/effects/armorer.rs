//! Spells of the plates: steel that locks, flies off and is thrust into the ground.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::{
    brush::{Brush, CHEST, around, chance, level, scattered, swell},
    stage::Stage,
    swarm::Chunk,
};
use crate::{
    combat::{
        cast::ActiveSpell,
        definition::{Look, Shape},
        shapes::Area,
        spells::SpellId,
    },
    render::scene::{
        effects::{Dab, forms::Form, strokes::Stroke, upwards},
        turned,
    },
};

/// Height of the face, in metres.
const FACE: f32 = 1.55;

/// One step of a spell. False leaves it to the common pictures.
pub(super) fn show(
    stage: &mut Stage,
    spell: SpellId,
    area: &Area,
    caster: Entity,
    [source, target]: [Vec2; 2],
) -> bool {
    let chest = stage.chest(target);
    match (spell, area.shape) {
        (SpellId::Headbutt, _) => {
            // A star right in front of the helmet, and the shock that goes on in
            // three arcs, one after the other.
            let way = (target - source).normalize_or(Vec2::X);
            let ahead = (source.distance(target) * 0.6).clamp(0.5, 0.9);
            let front = stage.stand(source + way * ahead) + Vec3::Y * FACE;
            stage.after(0.06, |stage| {
                stage.flash(Look::Light, front, 0.75);
                stage.spray(Look::Light, front, 3, 4.5);
                stage.act(source, 0.34, move |brush, _, part| {
                    for index in 0..3 {
                        let own = (part - index as f32 * 0.12) / 0.76;
                        if !(0.0..1.0).contains(&own) {
                            continue;
                        }
                        let ease = 1.0 - (1.0 - own).powi(2);
                        let far = 0.35 + 0.3 * index as f32 + 0.35 * ease;
                        let dab = Dab::new(Stroke::Cut, Look::Light)
                            .age(0.3 + own * 0.7)
                            .pull(0.4);
                        let ways = [level(way), level(way.perp())];
                        let reach = [far * 0.65, far];
                        brush.canvas.sweep(dab, front, ways, [-0.6, 0.6], reach);
                    }
                });
            });
        }
        (SpellId::LoweredVisor, _) => {
            // A plate of steel slides down to the eyes and locks.
            stage.act_on(caster, target, 0.6, |brush, at, part| {
                let down = (part * 3.2).min(1.0);
                let at = brush.stand(at) + Vec3::Y * (FACE + 0.75 * (1.0 - down * down));
                let gone = ((part - 0.6) / 0.4).max(0.0);
                let place = Transform::from_translation(at + level(Vec2::ONE) * 0.3)
                    .with_rotation(turned(TAU / 8.0))
                    .with_scale(Vec3::new(0.75, 0.55, 0.9));
                brush.solid(Form::Plate, Look::Slash, place, gone);
            });
            stage.after(0.19, |stage| {
                let face = stage.stand(target) + Vec3::Y * FACE;
                stage.flash(Look::Slash, face, 0.6);
                stage.spray(Look::Slash, face, 6, 4.5);
            });
        }
        (SpellId::Rally, Shape::Circle { radius }) => {
            // The call opens, and lances rise in ranks as it passes.
            stage.wave(Look::Rage, target, radius);
            stage.shout(Look::Rage, caster, target, 2.0);
            stage.act(area.origin, 1.0, move |brush, at, part| {
                for rank in 1..=2 {
                    for (_, way) in around(rank * 6, rank as f32 * 0.3) {
                        let own = (part - 0.1 * rank as f32) / 0.8;
                        let place = at + way * radius * rank as f32 * 0.4;
                        let size = Vec3::new(1.0, 1.8, 1.0);
                        let up = swell(own.clamp(0.0, 1.0), 0.2, 0.3);
                        brush.sprout((Form::Lance, Look::Rage), place, way * 0.12, size, up);
                    }
                }
            });
        }
        (SpellId::Lodestone, Shape::Circle { radius }) => {
            // Filings come in along the lines of a magnet, above and below.
            stage.act(area.origin, 0.4, move |brush, at, part| {
                let end = brush.stand(at) + Vec3::Y * CHEST;
                for (index, way) in around(18, 0.2) {
                    let reach = radius * if index % 3 == 0 { 0.6 } else { 1.0 };
                    let start = brush.stand(at + way * reach) + Vec3::Y * 0.2;
                    let bend = if index % 2 == 0 { 1.5 } else { -0.15 };
                    let point = |part: f32| {
                        start.lerp(end, part) + Vec3::Y * bend * (part * TAU / 2.0).sin()
                    };
                    let back = (part - 0.3).max(0.0);
                    let points = [0.0, 0.33, 0.66, 1.0].map(|it| point(back + (part - back) * it));
                    let dab = Dab::new(Stroke::Wisp, Look::Slash).seed(chance(index, 0.1));
                    brush.canvas.ribbon(dab, &points, |_| 0.13);
                    if index % 2 == 0 {
                        let nail = Transform::from_translation(points[3])
                            .with_rotation(Quat::from_rotation_y(part * 14.0 + index as f32))
                            .with_scale(Vec3::splat(0.3));
                        brush.solid(Form::Nail, Look::Slash, nail, 0.0);
                    }
                }
            });
            stage.after(0.38, |stage| stage.hit(Look::Rage, chest));
        }
        (SpellId::PlateBurst, Shape::Circle { radius }) => {
            stage.wave(Look::Slash, target, radius);
            stage.flash(Look::Fire, chest, 1.3);
            // The plates fly off in an arc and ring on the ground at the rim.
            const TIME: f32 = 0.38;
            const FALL: f32 = -20.0;
            for (index, way) in around(12, 0.0) {
                let rim = stage.stand(area.origin + way * radius * 0.95);
                let axis = level(way.perp());
                stage.add_chunk(Chunk {
                    form: Form::Plate,
                    look: Look::Slash,
                    at: chest,
                    velocity: (rim - chest) / TIME - Vec3::Y * FALL * TIME / 2.0,
                    pull: FALL,
                    age: 0.0,
                    life: 0.8,
                    size: 0.5,
                    shine: 0.15,
                    turn: Quat::from_rotation_y(index as f32),
                    spin: axis * 2.5,
                });
                stage.after(TIME, |stage| stage.spray(Look::Slash, rim, 2, 3.5));
            }
        }
        (SpellId::Bulwark, _) => {
            // A thread to the ally, then a large shield before them.
            let from = stage.chest(source);
            stage.act(source, 0.3, move |brush, _, part| {
                let at = from.lerp(chest, (part * 1.8).min(1.0));
                brush.tail(Look::Light, from.lerp(chest, part), at, 0.2, 1.0 - part);
            });
            stage.after(0.12, |stage| shield(stage, Look::Slash, target, 1.7));
        }
        (SpellId::ShieldWall, _) => shield(stage, Look::Slash, target, 1.9),
        (SpellId::QuakeLeap, Shape::Circle { radius }) => {
            // Where the feet land the ground jumps, one ring after the other.
            stage.blast(Look::Stone, area.origin, radius);
            stage.crack(Look::Stone, area.origin, radius * 1.1, 1.8);
        }
        (SpellId::Furrow, _) => {
            // The groove itself is a live picture: here only loose earth.
            for _ in 0..4 {
                let point = stage.point_in(area);
                stage.dust(Look::Stone, point, 0.5, 1);
            }
        }
        (SpellId::Planted, _) => {
            stage.wave(Look::Stone, target, 1.2);
            stage.dust(Look::Stone, target, 0.8, 6);
        }
        _ => return false,
    }
    true
}

/// A shield that appears before somebody, low enough to leave the face free.
fn shield(stage: &mut Stage, look: Look, target: Vec2, size: f32) {
    // Always towards the camera: seen from the side it would say nothing.
    let way = Vec2::splat(std::f32::consts::FRAC_1_SQRT_2);
    stage.act(target, 0.75, move |brush, at, part| {
        let up = swell(part, 0.2, 0.01);
        let gone = ((part - 0.6) / 0.4).max(0.0);
        let at = brush.stand(at + way * 0.8) + Vec3::Y * 0.05;
        let place = Transform::from_translation(at)
            .with_rotation(turned(way.to_angle()) * Quat::from_rotation_x(-0.25))
            .with_scale(Vec3::splat(size * (0.35 + 0.25 * up)));
        brush.canvas.solid(Form::Shield, look, place, 0.1, gone);
    });
    let front = stage.stand(target + way * 0.8) + Vec3::Y;
    stage.after(0.12, |stage| {
        stage.flash(Look::Light, front, 0.75);
        stage.wave(look, target, 1.3);
    });
}

/// What stays on the screen as long as the spell.
pub(super) fn lasting(brush: &mut Brush, active: &ActiveSpell, caster: Vec2) {
    match active.spell {
        SpellId::Furrow => furrow(brush, active),
        SpellId::Planted => rampart(brush, active.elapsed, caster),
        _ => {}
    }
}

/// Clods along both sides of a groove, which opens from the feet of the caster
/// and closes at the end.
fn furrow(brush: &mut Brush, active: &ActiveSpell) {
    const CLODS: usize = 14;
    /// Seconds to dig it all, and to close it.
    const DIG: f32 = 0.3;
    const CLOSE: f32 = 0.4;
    let def = active.spell.runic_def(active.rune);
    let Shape::Line { length, width } = def.steps[0].shape else {
        return;
    };
    let time = active.elapsed;
    let dug = (time / DIG).min(1.0);
    let left = ((def.duration() - time) / CLOSE).clamp(0.0, 1.0);
    let way = active.aim.direction;
    let along = |part: f32| active.aim.origin + way * length * part;
    // The dark earth in the middle.
    let count = (length / width).ceil() as usize;
    for part in 0..count {
        let share = (part as f32 + 0.5) / count as f32;
        if share <= dug {
            let dab = Dab::new(Stroke::Crack, Look::Stone)
                .seed(0.21 * part as f32)
                .age(0.3)
                .alpha(left);
            brush.lay(dab, along(share), width * 0.62, part as f32 * 1.9);
        }
    }
    for index in 0..CLODS {
        let part = index as f32 / (CLODS - 1) as f32;
        if part > dug {
            break;
        }
        for side in [-1.0_f32, 1.0] {
            // Uneven, but always in the same place.
            let own = chance(index, 0.4 + side * 0.2);
            let at = along(part) + way.perp() * side * width * (0.44 + 0.12 * own);
            let up = ((dug - part) * 6.0).clamp(0.0, 1.0) * left;
            let size = Vec3::new(0.5, 0.3 + 0.35 * own, 0.5);
            let form = if index % 3 == 0 {
                Form::Spike
            } else {
                Form::Slab
            };
            let lean = way.perp() * side * 0.6;
            brush.sprout((form, Look::Stone), at, lean, size, up);
        }
    }
}

/// Stones around the feet, one row higher at each beat.
fn rampart(brush: &mut Brush, time: f32, caster: Vec2) {
    const POSTS: usize = 9;
    let steps = SpellId::Planted.def().steps;
    for (row, step) in steps.iter().enumerate() {
        let age = time - step.at;
        if age < 0.0 {
            break;
        }
        // Each row comes out of the ground and settles on the one below.
        let rise = (age / 0.15).min(1.0);
        for (index, way) in around(POSTS, row as f32 * 0.35) {
            let place = caster + way * (0.85 - 0.05 * row as f32);
            let up = 0.14 + row as f32 * 0.26 * rise;
            let at = brush.stand(place) + Vec3::Y * up;
            let stone = Transform::from_translation(at)
                .with_rotation(
                    turned(way.to_angle()) * Quat::from_rotation_y(chance(index, 0.3) * 0.5),
                )
                .with_scale(Vec3::new(0.55, 0.38, 0.42) * (0.5 + 0.5 * rise));
            brush.solid(Form::Rock, Look::Stone, stone, 0.0);
        }
    }
}

/// Things that point outwards from somebody, for what gives the blows back.
pub(super) fn bristle(stage: &mut Stage, look: Look, caster: Entity, ground: Vec2) {
    stage.act_on(caster, ground, 0.6, move |brush, at, part| {
        let out = swell(part, 0.2, 0.4);
        let middle = brush.stand(at) + Vec3::Y * CHEST * 0.8;
        for (index, way) in scattered(11) {
            let up = 0.9 - 1.5 * chance(index, 0.6);
            let way = (level(way.normalize_or(Vec2::X)) + upwards() * up).normalize();
            let place = Transform::from_translation(middle + way * 0.35)
                .with_rotation(Quat::from_rotation_arc(Vec3::Y, way))
                .with_scale(Vec3::new(0.4, 0.75 * out, 0.4));
            brush.solid(Form::Spike, look, place, 0.0);
        }
    });
}
