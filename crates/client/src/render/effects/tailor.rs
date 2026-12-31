//! Spells of cloth and leather: threads, stitches, smoke and light feet.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use super::{
    brush::{AWAY, Brush, CHEST, around, chance, level, scattered, swell},
    stage::Stage,
    swarm::Mote,
};
use crate::{
    combat::{
        cast::ActiveSpell,
        definition::{Look, Shape},
        shapes::Area,
        spells::SpellId,
    },
    render::scene::effects::{Dab, across, forms::Form, strokes::Stroke, upwards},
};

/// Height of the head of a character, in metres.
const HEAD: f32 = 1.8;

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
        (SpellId::KindledMind, _) => {
            // Sparks climb to the head, where a flame takes.
            stage.act_on(caster, target, 1.0, |brush, at, part| {
                let feet = brush.stand(at);
                let head = feet + Vec3::Y * (HEAD + 0.2);
                for (index, way) in around(6, part * 7.0) {
                    let own = (part * 2.6 - 0.04 * index as f32).clamp(0.0, 1.0);
                    if own < 1.0 {
                        let point = |own: f32| (feet + level(way) * 0.9).lerp(head, own);
                        brush.tail(Look::Light, point(own - 0.25), point(own), 0.12, 0.9);
                    }
                }
                let lit = swell(((part - 0.3) / 0.7).max(0.0), 0.2, 0.4);
                brush.flame(Look::Fire, head, 0.85 * lit, 0.3, 0.1);
            });
        }
        (SpellId::LifeThread, Shape::Circle { radius }) => {
            // Six waving threads leave the hands of the caster.
            stage.act(area.origin, 0.75, move |brush, at, part| {
                let head = (part * 2.2).min(1.0);
                let tail = ((part - 0.35) / 0.65).max(0.0);
                for (index, way) in around(6, 0.2) {
                    let point = |share: f32| {
                        let wave = way.perp() * (share * TAU + index as f32).sin() * 0.45;
                        let up = Vec3::Y * CHEST * (1.0 - 0.35 * share);
                        brush.stand(at + way * radius * share + wave) + up
                    };
                    let points: Vec<Vec3> = (0..=12)
                        .map(|step| point(tail + (head - tail) * step as f32 / 12.0))
                        .collect();
                    let dab = Dab::new(Stroke::Wisp, Look::Light).seed(index as f32 * 0.17);
                    brush.canvas.ribbon(dab, &points, |_| 0.2);
                }
            });
            stage.pillar(Look::Light, target, 0.35);
            stage.shower(Look::Light, target, 1.2, 6);
        }
        (SpellId::Quarry, _) => {
            // Four corners close on the prey.
            stage.act(target, 0.6, |brush, at, part| {
                let middle = brush.stand(at) + Vec3::Y * CHEST;
                let far = 0.62 + 0.75 * (1.0 - (part * 2.4).min(1.0)).powi(2);
                let dab = Dab::new(Stroke::Needle, Look::Rage)
                    .alpha(((1.0 - part) * 3.0).min(1.0))
                    .pull(1.0);
                for (x, y) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
                    let corner = middle + (across() * x + upwards() * y) * far;
                    for arm in [across() * -x, upwards() * -y] {
                        let (from, to) = (corner + arm * 0.42, corner - arm * 0.12);
                        brush.canvas.streak(dab, from, to, 0.09);
                    }
                }
            });
            stage.after(0.22, |stage| stage.flash(Look::Rage, chest, 0.55));
        }
        (SpellId::ColdBlood, _) => {
            // The cold runs down from the head to the feet.
            for (index, way) in scattered(stage.room(14)) {
                let up = HEAD + 0.3 * chance(index, 0.2);
                let at = stage.stand(target + way * 0.5) + Vec3::Y * up;
                let mut drop = Mote::new(Stroke::Drop, Look::Frost, at, 0.65);
                drop.velocity = Vec3::NEG_Y * 2.6;
                drop.size = [0.14, 0.09];
                stage.after(chance(index, 0.5) * 0.15, |stage| stage.add_mote(drop));
            }
            stage.wrap(Look::Frost, caster, target);
            stage.after(0.3, |stage| stage.wave(Look::Frost, target, 1.3));
        }
        (SpellId::Whistle, _) => {
            // Three notes hop from the mouth to the friend.
            let mouth = stage.stand(source) + Vec3::Y * HEAD;
            let end = stage.stand(target) + Vec3::Y * HEAD;
            stage.act(source, 0.65, move |brush, _, part| {
                for index in 0..3 {
                    let own = (part * 1.5 - index as f32 * 0.22).clamp(0.0, 1.0);
                    if (0.01..0.99).contains(&own) {
                        let hop = Vec3::Y * 0.6 * (own * 3.0 * PI).sin().abs();
                        let at = mouth.lerp(end, own) + hop;
                        let dab = Dab::new(Stroke::Note, Look::Light);
                        brush.face(dab, at, 0.25, (own * 9.0).sin() * 0.3);
                    }
                }
            });
            stage.after(0.4, |stage| {
                stage.wave(Look::Light, target, 1.4);
                stage.rise(Look::Light, target, 5);
            });
        }
        (SpellId::Chrysalis, _) => stage.rise(Look::Leaf, target, 3),
        (SpellId::RuneLining, _) => stage.rise(Look::Frost, target, 5),
        (SpellId::PatchUp, _) => {
            // Two rows of stitches cross over the wound.
            stage.act_on(caster, target, 0.8, |brush, at, part| {
                let middle = brush.stand(at) + Vec3::Y * CHEST;
                let alpha = ((1.0 - part) * 3.0).min(1.0);
                for (index, side) in [-1.0, 1.0].into_iter().enumerate() {
                    let along = (across() * side + upwards()).normalize();
                    let cross = (across() - upwards() * side).normalize();
                    let shown = (part * 9.0 - index as f32 * 2.2).clamp(0.0, 5.0);
                    for stitch in 0..shown as usize {
                        let at = middle + along * (stitch as f32 - 2.0) * 0.24;
                        let dab = Dab::new(Stroke::Needle, Look::Leaf).alpha(alpha).pull(1.0);
                        let ray = cross * 0.17;
                        brush.canvas.streak(dab, at - ray, at + ray, 0.055);
                    }
                }
            });
            stage.rise(Look::Leaf, target, 6);
        }
        (SpellId::Caltrops, _) => {
            // A glint on some of the nails.
            for _ in 0..3 {
                let at = stage.point_in(area);
                let at = stage.stand(at) + Vec3::Y * 0.25;
                let mut glint = Mote::new(Stroke::Star, Look::Slash, at, 0.25);
                glint.size = [0.3, 0.05];
                stage.add_mote(glint);
            }
        }
        (SpellId::Gust, Shape::Circle { radius }) => {
            stage.wave(Look::Frost, target, radius);
            // The air turns while it runs away.
            stage.act(area.origin, 0.5, move |brush, at, part| {
                for (index, way) in around(9, 0.0) {
                    let own = 0.85 + 0.15 * chance(index, 0.2);
                    let up = Vec3::Y * (0.3 + 0.6 * chance(index, 0.7));
                    let point = |part: f32| {
                        let turned = Vec2::from_angle(part * 1.1).rotate(way);
                        brush.stand(at + turned * radius * own * (0.2 + 0.8 * part)) + up
                    };
                    let head = 1.0 - (1.0 - part).powi(2);
                    let points: Vec<Vec3> = (0..=6)
                        .map(|step| point((head - 0.4 * (1.0 - step as f32 / 6.0)).max(0.0)))
                        .collect();
                    let dab = Dab::new(Stroke::Wisp, Look::Frost)
                        .seed(own)
                        .alpha(0.8 * (1.0 - part * part));
                    brush.canvas.ribbon(dab, &points, |_| 0.22);
                }
            });
            stage.dust(Look::Stone, area.origin, radius * 0.7, 12);
        }
        (SpellId::DewTrail, _) => {
            // The drops wet the ground.
            for _ in 0..3 {
                let point = stage.point_in(area);
                stage.wave(Look::Frost, point, 0.4);
            }
        }
        (SpellId::StaticSteps, _) => {
            stage.spray(Look::Light, stage.stand(target) + Vec3::Y * 0.2, 5, 4.0);
        }
        (SpellId::Trip, _) => {
            // A low sweep, and the dust of who stumbles.
            let way = (target - source).normalize_or(Vec2::X);
            let reach = source.distance(target).clamp(1.2, 2.6) + 0.3;
            stage.act(source, 0.28, move |brush, at, part| {
                let blade = super::brush::Blade::new(way, reach, 1.5);
                brush.cut(Look::Slash, brush.stand(at) + Vec3::Y * 0.25, blade, part);
            });
            stage.after(0.1, |stage| {
                stage.flash(Look::Slash, stage.stand(target) + Vec3::Y * 0.3, 0.5);
                stage.dust(Look::Stone, target, 0.8, 7);
            });
        }
        (SpellId::OnTheTrail, _) => {
            // Prints run ahead, left and right.
            let way = area.direction;
            stage.act(area.origin, 1.0, move |brush, at, part| {
                for index in 0..8 {
                    let own = part * 1.5 - index as f32 * 0.06;
                    if (0.0..1.0).contains(&own) {
                        let side = if index % 2 == 0 { 0.24 } else { -0.24 };
                        let place = at + way * (0.6 + index as f32 * 0.55) + way.perp() * side;
                        let dab =
                            Dab::new(Stroke::Footprint, Look::Rage).alpha(swell(own, 0.1, 0.5));
                        brush.lay(dab, place, 0.27, way.to_angle() - AWAY.to_angle());
                    }
                }
            });
            stage.wave(Look::Rage, target, 1.2);
        }
        (SpellId::SmokeScreen, _) => stage.dust(Look::Stone, target, 0.7, 4),
        _ => return false,
    }
    true
}

/// What stays on the screen as long as the spell.
pub(super) fn lasting(brush: &mut Brush, active: &ActiveSpell, caster: Vec2) {
    let time = active.elapsed;
    let feet = brush.stand(caster);
    let grown = (time * 5.0).min(1.0);
    let radius = match active
        .spell
        .runic_def(active.rune)
        .steps
        .first()
        .map(|step| step.shape)
    {
        Some(Shape::Circle { radius }) => radius,
        _ => 0.0,
    };
    match active.spell {
        SpellId::Chrysalis => {
            // A green thread winds up around the body, thick in the middle.
            const POINTS: usize = 40;
            let closed = (time * 2.0).clamp(0.1, 1.0);
            let points: Vec<Vec3> = (0..=POINTS)
                .map(|step| {
                    let part = step as f32 / POINTS as f32 * closed;
                    let turn = part * TAU * 5.0 + time * 1.5;
                    let wide = 0.2 + 0.55 * (part * PI).sin();
                    let way = level(Vec2::from_angle(turn)) * wide;
                    feet + way + Vec3::Y * (0.05 + part * 2.0)
                })
                .collect();
            let dab = Dab::new(Stroke::Wisp, Look::Leaf);
            // A tail has a thin end: this thread is as thick everywhere.
            for part in points.windows(9).step_by(8) {
                brush.canvas.ribbon(dab, part, |_| 0.16);
            }
        }
        SpellId::RuneLining => {
            // Six letters go around the chest.
            for (index, way) in around(6, time * 2.0) {
                let up = CHEST + 0.12 * (time * 3.0 + index as f32).sin();
                let at = feet + level(way) * 0.85 + Vec3::Y * up;
                let dab = Dab::new(Stroke::Glyph, Look::Frost)
                    .seed(chance(index, 0.7))
                    .alpha(grown);
                brush.canvas.face(dab, at, Vec2::splat(0.24), 0.0);
            }
        }
        SpellId::Caltrops => {
            for (index, off) in scattered(20) {
                let up = (time * 5.0 - chance(index, 0.1)).clamp(0.0, 1.0);
                let at = brush.stand(active.aim.point + off * radius * 0.95);
                let at = at + Vec3::Y * (0.08 + 1.2 * (1.0 - up));
                let place = Transform::from_translation(at)
                    .with_rotation(Quat::from_rotation_y(chance(index, 0.6) * TAU))
                    .with_scale(Vec3::splat(0.42));
                brush.solid(Form::Nail, Look::Slash, place, 0.0);
            }
        }
        SpellId::SmokeScreen => {
            // Each puff grows, thins out and starts again. Thin enough to see who
            // is on our side inside it.
            for (index, off) in scattered(22) {
                let part = (time * 0.45 + chance(index, 0.37)).fract();
                let at = brush.stand(caster + off * radius * 0.92);
                let at = at + Vec3::Y * (0.25 + 0.9 * part);
                let dab = Dab::new(Stroke::Smoke, Look::Stone)
                    .seed(chance(index, 0.8))
                    .age(part * 0.6)
                    .alpha(0.5 * swell(part, 0.25, 0.5) * grown);
                brush.face(dab, at, 0.6 + 0.55 * part, time * 0.2 + index as f32);
            }
        }
        SpellId::DewTrail => {
            // Drops fall all around, each one on its own spot.
            for (index, off) in scattered(12) {
                let part = (time * 1.4 + chance(index, 0.29)).fract();
                let at = brush.stand(caster + off * radius);
                let at = at + Vec3::Y * (0.1 + 2.0 * (1.0 - part * part));
                let dab = Dab::new(Stroke::Drop, Look::Frost);
                brush.face(dab, at, 0.13, 0.0);
            }
        }
        SpellId::StaticSteps => {
            // Short bolts jump out of the feet and change many times a second.
            let beat = (time * 12.0) as usize;
            for bolt in 0..4 {
                let way = Vec2::from_angle((beat * 5 + bolt * 3) as f32 * 2.4);
                let far = radius * (0.6 + 0.4 * chance(beat + bolt, 0.3));
                let from = feet + Vec3::Y * 0.2;
                let to = brush.stand(caster + way * far) + Vec3::Y * 0.1;
                let dab = Dab::new(Stroke::Bolt, Look::Light)
                    .seed(chance(beat, bolt as f32))
                    .pull(0.3);
                brush.canvas.ribbon(dab, &[from, to], |_| 0.3);
            }
        }
        SpellId::WindWall => {
            let step = &active.spell.def().steps[0];
            let Shape::Wall { length, .. } = step.shape else {
                return;
            };
            let way = active.aim.direction;
            let middle = active.aim.origin + way * step.aim_offset;
            wind(brush, middle, way, length, time);
        }
        _ => {}
    }
}

/// Air that runs up along a wall, seen by what it carries.
fn wind(brush: &mut Brush, middle: Vec2, way: Vec2, length: f32, time: f32) {
    let place = |along: f32, off: f32| middle + way.perp() * length * along + way * off;
    for index in 0..13 {
        let own = chance(index, 0.4);
        let along = (index as f32 + 0.5) / 13.0 - 0.5;
        let part = (time * (0.9 + 0.4 * own) + own).fract();
        let point = |part: f32| {
            let off = (part * 5.0 + own * TAU).sin() * 0.2;
            let slide = (part - 0.5) * 0.16;
            brush.stand(place(along + slide, off)) + Vec3::Y * (0.1 + 2.1 * part)
        };
        let points: Vec<Vec3> = (0..=6)
            .map(|step| point((part - 0.5 * (1.0 - step as f32 / 6.0)).max(0.0)))
            .collect();
        let dab = Dab::new(Stroke::Wisp, Look::Frost)
            .seed(own)
            .alpha(swell(part, 0.2, 0.3));
        brush.canvas.ribbon(dab, &points, |_| 0.3);
    }
}
