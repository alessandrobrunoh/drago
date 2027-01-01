//! Spells of the runic weapons. The shape of what is seen belongs to the spell,
//! and what it is made of to the rune: fire, stone, light or arcane, and plain
//! steel when there is none.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::{
    brush::{Blade, Brush, CHEST, around, chance, level, look_of, scattered, swell},
    live::{arrow, embers, fire_pool},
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
        (SpellId::RunicCircle | SpellId::RunicArtCircle, Shape::Circle { radius }) => {
            circle(brush, rune, area.origin, radius, time, left);
        }
        (SpellId::RunicBarrier, Shape::Wall { length, .. }) => {
            wall(brush, look, &area, length, time, left);
        }
        // Where it is about to fall.
        (SpellId::RunicMeteor, Shape::Circle { radius }) => {
            let near = (time / step.at.max(0.01)).min(1.0);
            brush.pool(look, area.origin, radius, 0.2 + 0.4 * near);
            sign(brush, rune, area.origin, radius * 0.6, 0.0, time, near);
        }
        (SpellId::RunicDance, Shape::Circle { radius }) => {
            let turn = active.aim.direction.to_angle() + time / def.channel * TAU * 3.0;
            whirl(brush, look, caster, radius, turn);
        }
        (SpellId::RunicFireArt, _) => thread(brush, look, caster, active.aim.point, time),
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

/// The light behind the blade of who turns while running.
fn whirl(brush: &mut Brush, look: Look, at: Vec2, radius: f32, turn: f32) {
    let middle = brush.stand(at) + Vec3::Y * CHEST * 0.85;
    for (side, reach) in [(0.0, radius), (TAU / 2.0, radius * 0.86)] {
        let blade = Blade::new(Vec2::from_angle(turn + side - 1.25), reach, 2.7);
        brush.cut(look, middle, blade, 0.42);
    }
}

/// What holds somebody from afar: it runs from the hands to the prey, or to the
/// friend, and a ring closes on them at each beat.
fn thread(brush: &mut Brush, look: Look, from: Vec2, to: Vec2, time: f32) {
    let ends = [from, to].map(|at| brush.stand(at) + Vec3::Y * CHEST);
    for index in 0..4 {
        let part = (time * 1.6 + index as f32 / 4.0).fract();
        let point = |part: f32| {
            let bend = Vec3::Y * (part * TAU / 2.0).sin() * (0.35 + 0.25 * index as f32);
            ends[0].lerp(ends[1], part) + bend
        };
        let back = (part - 0.35).max(0.0);
        let points = [0.0, 0.5, 1.0].map(|step| point(back + (part - back) * step));
        let dab = Dab::new(Stroke::Wisp, look)
            .seed(index as f32 * 0.3)
            .alpha(swell(part, 0.15, 0.2));
        brush.canvas.ribbon(dab, &points, |_| 0.2);
    }
    let ring = Dab::new(Stroke::Ring, look).age(1.0 - time.fract() * 0.8);
    brush.lay(ring.alpha(0.8), to, 1.1, 0.0);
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
                // A tall one and a low one, and some that end in a point.
                let tall = if index % 2 == 0 { 1.55 } else { 1.1 };
                let size = Vec3::new(1.12 - 0.2 * own, tall + 0.35 * own, 1.15);
                let form = if own > 0.7 { Form::Spike } else { Form::Slab };
                // Flat along the wall, each one a little on its own.
                let side = if index % 2 == 0 { 1.0 } else { -1.0 };
                let lean = area.direction * side * (0.06 + 0.2 * own);
                let lean = Vec2::from_angle((own - 0.5) * 0.9).rotate(lean);
                let size = if form == Form::Spike {
                    size * Vec3::new(1.7, 1.1, 1.7)
                } else {
                    size
                };
                brush.sprout((form, look), place(share), lean, size, grown(share));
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

/// Three arrows that open like a fan, and the front that they push ahead: it is
/// as wide as what they hit.
fn volley(stage: &mut Stage, rune: Option<Rune>, area: &Area, [length, angle]: [f32; 2]) {
    let look = look_with(rune);
    let ahead = area.direction;
    stage.act(area.origin, 0.26, move |brush, at, part| {
        let far = length * part;
        for side in [-1.0, 0.0, 1.0] {
            let way = Vec2::from_angle(side * angle * 0.36).rotate(ahead);
            let place = brush.aloft(at + way * far, way);
            arrow(brush, rune, place, way, 1.2);
        }
        let front = brush.stand(at) + Vec3::Y * 0.35;
        let dab = Dab::new(Stroke::Cut, look).age(0.3 + part * 0.6).alpha(0.8);
        let ways = [level(ahead), level(ahead.perp())];
        let turns = [-angle * 0.5, angle * 0.5];
        brush
            .canvas
            .sweep(dab, front, ways, turns, [far * 0.84, far]);
    });
    for side in [-1.0, 0.0, 1.0] {
        let way = Vec2::from_angle(side * angle * 0.36).rotate(ahead);
        let end = area.origin + way * length * 0.95;
        stage.after(0.24, |stage| {
            stage.dust(earth(look), end, 0.5, 2);
            stage.spray(look, stage.stand(end) + Vec3::Y * 0.3, 2, 3.0);
        });
    }
}

/// The ground that opens under what falls, with the light of its rune inside. The
/// bursts of fire and of stone already open it.
fn split(stage: &mut Stage, look: Look, ground: Vec2, radius: f32) {
    if !matches!(look, Look::Fire | Look::Stone) {
        stage.crack(earth(look), ground, radius, 1.6);
    }
}

/// What a blow does for the friends around it.
fn gift(stage: &mut Stage, look: Look, center: Vec2, radius: f32) {
    stage.wave(look, center, radius);
    stage.shower(look, center, radius * 0.8, 6);
    stage.rise(look, center, 4);
}

/// A step of a runic spell. False when it is drawn like those of the others.
pub(super) fn step(
    stage: &mut Stage,
    spell: SpellId,
    rune: Option<Rune>,
    area: &Area,
    (caster, target): (Entity, Vec2),
) -> bool {
    if !spell.is_runic() {
        return false;
    }
    let look = look_with(rune);
    let way = area.direction;
    match (spell, area.shape) {
        // Nothing stays of the arcane one: all that it does is seen now.
        (SpellId::RunicCircle, Shape::Circle { radius }) if look == Look::Arcane => {
            stage.blast(look, area.origin, radius);
            stage.shower(look, area.origin, radius * 0.8, 6);
        }
        // Their picture is already there: only what they do each time is new.
        (SpellId::RunicCircle | SpellId::RunicArtCircle, Shape::Circle { radius }) => {
            stage.wave(look, area.origin, radius);
            stage.spray(look, stage.stand(area.origin) + Vec3::Y * 0.3, 9, 3.6);
        }
        (SpellId::RunicBarrier, _) => {
            for _ in 0..stage.room(6) {
                let point = stage.point_in(area);
                stage.dust(earth(look), point, 0.5, 1);
            }
        }
        (SpellId::RunicFireArt, _) => {
            stage.wave(look, target, 1.2);
            stage.hit(look, stage.chest(target));
        }
        (SpellId::RunicMeteor, Shape::Circle { radius }) => {
            stage.blast(look, area.origin, radius);
            split(stage, look, area.origin, radius * 0.9);
            let middle = stage.stand(area.origin) + Vec3::Y * 0.4;
            stage.spray(Look::Stone, middle, 9, 6.5);
        }
        (SpellId::RunicSkyArrow, Shape::Circle { radius }) => {
            stage.blast(look, area.origin, radius);
            split(stage, look, area.origin, radius * 0.6);
        }
        (SpellId::RunicFan, Shape::Cone { length, angle }) => {
            volley(stage, rune, area, [length, angle.to_radians()]);
        }
        (SpellId::RunicHush, Shape::Cone { length, angle }) => {
            // Two blades cross, and the voices go out with the second one.
            let angle = angle.to_radians();
            for (side, tilt, wait) in [(1.0, 0.35, 0.0), (-1.0, 0.2, 0.09)] {
                let blade = Blade {
                    side,
                    tilt,
                    ..Blade::new(way, length, angle)
                };
                stage.after(wait, |stage| {
                    stage.cut(look, caster, area.origin, blade);
                });
            }
            stage.after(0.12, |stage| hush(stage, area.origin, way, length, angle));
        }
        (SpellId::RunicStrike, Shape::Unit) => {
            // Right across who was chosen.
            stage.act(target, 0.28, move |brush, at, part| {
                let middle = brush.stand(at - way * 1.1) + Vec3::Y * CHEST;
                let blade = Blade {
                    tilt: 0.55,
                    ..Blade::new(way, 2.0, 2.1)
                };
                brush.cut(look, middle, blade, part);
            });
            stage.after(0.05, |stage| {
                stage.hit(look, stage.chest(target));
                stage.flash(look, stage.chest(target), 0.7);
            });
        }
        (SpellId::RunicSpin, Shape::Circle { radius }) => {
            // Once around, in two halves that follow each other.
            for (side, wait) in [(0.0, 0.0), (TAU / 2.0, 0.08)] {
                let blade = Blade::new(Vec2::from_angle(side).rotate(way), radius, 3.3);
                stage.after(wait, |stage| {
                    stage.cut(look, caster, area.origin, blade);
                });
            }
            stage.wave(look, area.origin, radius);
        }
        // The blade itself is a live picture.
        (SpellId::RunicDance, Shape::Circle { radius }) => {
            stage.wave(look, area.origin, radius);
            stage.spray(look, stage.chest(area.origin), 4, 5.0);
        }
        (SpellId::RunicOverhead, Shape::Line { length, width }) => {
            stage.act_on(caster, area.origin, 0.32, move |brush, at, part| {
                let middle = brush.stand(at) + Vec3::Y * CHEST * 0.9;
                brush.chop(look, middle, way, length * 0.92, part);
            });
            // The ground splits where the blade falls.
            stage.after(0.1, |stage| {
                sweep(stage, look, area, [length, width * 0.6], 0.5);
                let place = area.origin + way * length * 0.6;
                stage.crack(earth(look), place, width * 0.9, 1.1);
                stage.dust(earth(look), place, width * 0.6, 7);
                stage.spray(look, stage.stand(place) + Vec3::Y * 0.2, 9, 5.5);
            });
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
        (_, Shape::Circle { radius }) => gift(stage, look, area.origin, radius),
        _ => return false,
    }
    true
}

/// Closed mouths over the ground that the slash has silenced.
fn hush(stage: &mut Stage, from: Vec2, way: Vec2, length: f32, angle: f32) {
    for side in [-0.3, 0.0, 0.3] {
        let place = from + Vec2::from_angle(side * angle).rotate(way) * length * 0.68;
        stage.act(place, 0.6, |brush, at, part| {
            let up = 1.1 + 0.5 * part;
            let dab = Dab::new(Stroke::Muted, Look::Arcane).alpha(swell(part, 0.15, 0.4));
            let at = brush.stand(at) + Vec3::Y * up;
            brush.face(dab, at, 0.32, 0.0);
        });
    }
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
