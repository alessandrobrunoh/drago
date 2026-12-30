//! Spells of the runic weapons. The shape of what is seen belongs to the spell,
//! and what it is made of to the rune: fire, stone, light or arcane, and plain
//! steel when there is none.
use std::f32::consts::TAU;

use bevy::prelude::*;

use super::{
    FLIGHT_HEIGHT,
    live::Picture,
    stage::{Stage, effect_row, swing},
};
use crate::{
    combat::{
        cast::{ActiveSpell, Casting, step_area},
        definition::{Delivery, Look, Shape},
        shapes::Area,
        spells::SpellId,
    },
    items::catalog::Rune,
    render::{
        atlas::{BLOCK, Frame, TRAP, rune_icon},
        frames,
    },
    world::{
        grid::Map,
        iso::{LAYER_EFFECT, LAYER_GROUND_SIGNAL, to_screen},
    },
};

/// Tiles reached by the picture of a swing, of an explosion and of a circle.
const SWING_REACH: f32 = 2.5;
const EXPLOSION_REACH: f32 = 2.0;
const CIRCLE_REACH: f32 = 3.0;

const ON_GROUND: f32 = LAYER_GROUND_SIGNAL + 1.0;

/// Places spread evenly, always the same: `share` goes from 0 to 1.
fn spread(index: usize) -> (f32, f32) {
    let i = index as f32 + 0.5;
    ((i * 0.618_034).fract(), (i * 0.754_878).fract())
}

/// The rune in the middle of what it does, as if it were painted on the ground.
fn symbol(pictures: &mut Vec<Picture>, rune: Option<Rune>, at: Vec2, size: f32) {
    if let Some(rune) = rune {
        let mut mark = Picture::rune(rune_icon(rune), at, ON_GROUND + 0.5, size);
        mark.transform.scale.y *= 0.6;
        pictures.push(mark);
    }
}

/// One of the pieces that move over an area for as long as it lasts.
fn piece(look: Look, time: f32, index: usize) -> &'static Frame {
    let turn = (time * 11.0) as usize + index * 3;
    match look {
        Look::Fire => &frames::FLAMES[0][turn % 4],
        Look::Light => &frames::SPARKS[Look::Light as usize][turn % 2],
        look => &frames::SPARKS[effect_row(look)][turn / 3 % 2],
    }
}

fn disc(pictures: &mut Vec<Picture>, look: Look, at: Vec2, radius: f32, time: f32) {
    let row = match look {
        Look::Fire => 0,
        Look::Light => 1,
        _ => 2,
    };
    let frame = &frames::CIRCLES[row][(time * 8.0) as usize % 4];
    pictures.push(Picture::new(frame, at, ON_GROUND, radius / CIRCLE_REACH));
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

/// The symbol in the area of a spell about to start: what is coming can be told
/// apart before it hits.
pub(super) fn coming(map: &Map, pictures: &mut Vec<Picture>, cast: &Casting) {
    let def = cast.spell.runic_def(cast.rune);
    // Nobody is told where a trap is about to be hidden.
    if def.delivery != Delivery::Area || cast.spell == SpellId::RunicTrap {
        return;
    }
    let Some(step) = def.steps.first() else {
        return;
    };
    if matches!(step.shape, Shape::Unit | Shape::Contact) {
        return;
    }
    let area = step_area(def, step, &cast.aim, cast.aim.origin, cast.aim.point);
    symbol(pictures, cast.rune, map.to_screen(middle(&area)), 1.5);
}

/// Whether [`lasting`] draws it, with its rune.
pub(super) fn is_lasting(spell: SpellId) -> bool {
    use SpellId::*;
    matches!(
        spell,
        RunicHalo | RunicCircle | RunicSkyRain | RunicBarrier | RunicTrap | RunicCataclysm
    )
}

/// What stays as long as the spell. Not even one of them can be left without a
/// picture: whoever stands inside has to know why it hurts, or why it heals.
pub(super) fn lasting(
    map: &Map,
    pictures: &mut Vec<Picture>,
    active: &ActiveSpell,
    caster: Vec2,
    now: f32,
) -> bool {
    let def = active.spell.runic_def(active.rune);
    let Some(step) = def.steps.first() else {
        return false;
    };
    let (time, rune) = (active.elapsed, active.rune);
    // Without a rune the light of a staff has no color yet.
    let look = if rune.is_some() {
        def.look
    } else {
        Look::Slash
    };
    let area = step_area(def, step, &active.aim, caster, active.aim.point);
    let middle = map.to_screen(area.origin);
    match (active.spell, area.shape) {
        // It goes around who keeps it lit, so it is not confused with a circle
        // that somebody left there.
        (SpellId::RunicHalo, Shape::Circle { radius }) => {
            const PIECES: usize = 12;
            // Who keeps it lit is not counting: the clock is the one of the game.
            disc(pictures, look, middle, radius, now);
            symbol(pictures, rune, middle, 1.6);
            for i in 0..PIECES {
                let turn = i as f32 / PIECES as f32 * TAU + now * 0.7;
                let place = area.origin + Vec2::from_angle(turn) * radius;
                let lift = Vec2::Y * (5.0 + 2.5 * (now * 4.0 + i as f32).sin());
                let at = map.to_screen(place) + lift;
                // In front of who is behind them, and behind who is in front.
                let size = if look == Look::Fire { 0.75 } else { 1.0 };
                pictures.push(Picture::new(
                    piece(look, now, i),
                    at,
                    map.depth(place),
                    size,
                ));
            }
        }
        (SpellId::RunicCircle, Shape::Circle { radius }) => {
            const PIECES: usize = 16;
            disc(pictures, look, middle, radius, time);
            symbol(pictures, rune, middle, 1.8);
            for i in 0..PIECES {
                let (far, turn) = spread(i);
                let way = Vec2::from_angle(turn * TAU) * radius * far.sqrt() * 0.92;
                let rise = (time * 0.8 + far).fract();
                let place = map.to_screen(area.origin + way);
                let lift = if look == Look::Fire { 6.0 } else { 22.0 * rise };
                let frame = piece(look, time, i);
                pictures.push(Picture::new(
                    frame,
                    place + Vec2::Y * lift,
                    LAYER_EFFECT,
                    1.0,
                ));
            }
        }
        (SpellId::RunicSkyRain, Shape::Circle { radius }) => {
            disc(pictures, look, middle, radius, time);
            symbol(pictures, rune, middle, 1.8);
        }
        (SpellId::RunicBarrier, Shape::Wall { length, .. }) => {
            wall(map, pictures, &area, look, length, time);
            symbol(pictures, rune, middle, 1.4);
        }
        (SpellId::RunicTrap, _) => {
            pictures.push(Picture::rune(&TRAP, middle, ON_GROUND + 0.2, 1.0));
            symbol(pictures, rune, middle, 0.8);
        }
        (SpellId::RunicCataclysm, Shape::Line { length, width }) => {
            let trail = def.trail.map_or(0.0, |trail| trail.duration);
            let since = time - step.at;
            if !(0.0..trail).contains(&since) {
                return true;
            }
            // It goes out at the end instead of vanishing.
            let shown = (((trail - since) / 0.5).min(1.0) * 42.0) as usize;
            for i in 0..shown {
                let (along, aside) = spread(i);
                let place = area.origin
                    + area.direction * length * along
                    + area.direction.perp() * width * (aside - 0.5);
                let at = map.to_screen(place);
                let rise = (time * 0.9 + aside).fract();
                let picture = match look {
                    Look::Stone if i % 3 == 0 => {
                        let mut slab = Picture::rune(&BLOCK, at, LAYER_EFFECT - 0.1, 0.8);
                        slab.transform.scale.y *= 0.5;
                        slab
                    }
                    Look::Fire => {
                        Picture::new(piece(look, time, i), at + Vec2::Y * 6.0, LAYER_EFFECT, 1.1)
                    }
                    _ => {
                        let lift = Vec2::Y * 20.0 * rise;
                        Picture::new(piece(look, time, i), at + lift, LAYER_EFFECT, 1.0)
                    }
                };
                pictures.push(picture);
            }
            let middle = area.origin + area.direction * length * 0.5;
            symbol(pictures, rune, map.to_screen(middle), 1.8);
        }
        _ => return false,
    }
    true
}

/// Flames, blocks that nobody can walk through, or a curtain of light.
fn wall(map: &Map, pictures: &mut Vec<Picture>, area: &Area, look: Look, length: f32, time: f32) {
    let count = if look == Look::Stone { 13 } else { 17 };
    let grown = (time / 0.18).min(1.0);
    for i in 0..count {
        let share = i as f32 / (count - 1) as f32 - 0.5;
        let place = area.origin + area.direction.perp() * length * share;
        let at = map.to_screen(place);
        // Whoever is behind the wall is behind its picture too.
        let layer = map.depth(place);
        let picture = match look {
            Look::Stone => {
                let mut block = Picture::rune(&BLOCK, at, layer, 1.0);
                block.transform.scale.y = grown * if i % 2 == 0 { 1.0 } else { 0.86 };
                block
            }
            Look::Light => {
                let mut beam = Picture::new(&frames::PILLAR[0][3], at, layer, 1.0);
                let shimmer = 0.36 + 0.06 * (time * 5.0 + i as f32 * 1.3).sin();
                beam.transform.scale = Vec3::new(0.5, shimmer * grown, 1.0);
                beam
            }
            Look::Fire => {
                let at = at + Vec2::Y * 9.0;
                Picture::new(piece(look, time, i), at, layer, 1.5 * grown)
            }
            look => {
                let at = at + Vec2::Y * (4.0 + 5.0 * (i % 3) as f32);
                Picture::new(piece(look, time, i), at, layer, 1.2)
            }
        };
        pictures.push(picture);
    }
}

/// An arrow is still an arrow, with its rune behind it.
pub(super) fn tail(pictures: &mut Vec<Picture>, head: &Picture, active: &ActiveSpell) {
    let Some(rune) = active.rune else {
        return;
    };
    let look = look_of(rune);
    let size = if active.spell == SpellId::RunicDragonArrow {
        1.8
    } else {
        1.0
    };
    let at = head.transform.translation.truncate();
    let way = to_screen(active.aim.direction).normalize_or_zero();
    for i in 1..=5 {
        let sway = (active.elapsed * 40.0 + i as f32 * 1.7).sin() * i as f32 * 0.5;
        let place = at - way * (i as f32 * 5.0 * size) + way.perp() * sway * size;
        let frame = if look == Look::Fire && size > 1.0 {
            piece(look, active.elapsed, i)
        } else {
            &frames::SPARKS[effect_row(look)][i / 2]
        };
        pictures.push(Picture::new(frame, place, LAYER_EFFECT, size));
    }
}

pub(super) fn look_of(rune: Rune) -> Look {
    match rune {
        Rune::Fire => Look::Fire,
        Rune::Stone => Look::Stone,
        Rune::Holy => Look::Light,
        Rune::Arcane => Look::Arcane,
    }
}

fn blast(stage: &mut Stage, look: Look, at: Vec2, radius: f32) {
    match look {
        Look::Fire => {
            let transform = Transform::from_translation(at.round().extend(LAYER_EFFECT))
                .with_scale(Vec3::splat(radius / EXPLOSION_REACH));
            stage.animate(&frames::EXPLOSION[0], transform, 0.45, 0.0);
            stage.burst(look, at, 12, 40.0 * radius);
        }
        Look::Light => {
            stage.wave(look, at, radius);
            stage.play(&frames::PILLAR[0], at, LAYER_EFFECT, 0.45, 0.0);
            stage.rise(look, at, 12);
        }
        look => {
            stage.wave(look, at, radius);
            stage.burst(look, at, 14, 40.0 * radius);
        }
    }
}

/// Goes over the ground from the caster to the end, one row after the other.
fn sweep(stage: &mut Stage, look: Look, area: &Area, length: f32, width: f32, time: f32) {
    let frames: &'static [Frame] = if look == Look::Fire {
        &frames::FLAMES[0]
    } else {
        &frames::IMPACTS[effect_row(look)]
    };
    let rows = (length * 1.6).ceil() as usize;
    let lanes = (width * 1.4).ceil() as usize;
    for row in 0..rows {
        let share = (row as f32 + 0.5) / rows as f32;
        for lane in 0..lanes {
            let aside = ((lane as f32 + 0.5) / lanes as f32 - 0.5) * width;
            let place =
                area.origin + area.direction * length * share + area.direction.perp() * aside;
            let at = stage.map.to_screen(place) + Vec2::Y * 5.0;
            stage.play(frames, at, LAYER_EFFECT, 0.32, share * time);
        }
    }
}

fn blade(stage: &mut Stage, look: Look, area: &Area, length: f32, angle: f32) {
    // The claws leave behind them the color of the fire.
    let kind = if look == Look::Fire {
        SpellId::Claw
    } else {
        SpellId::Slash
    };
    let at = stage.map.to_screen(area.origin);
    let transform = Transform::from_translation(at.round().extend(LAYER_EFFECT))
        .with_scale(Vec3::splat(length / SWING_REACH));
    stage.animate(swing(kind, area.direction), transform, 0.26, 0.0);
    for _ in 0..(length * 5.0) as usize {
        let turn = (stage.rng.0.unit() - 0.5) * angle.to_radians();
        let way = Vec2::from_angle(turn).rotate(area.direction);
        let end = area.origin + way * length * stage.between(0.6, 0.95);
        let at = stage.map.to_screen(end) + Vec2::Y * FLIGHT_HEIGHT * 0.6;
        let life = stage.between(0.2, 0.42);
        stage.emit(look, at, to_screen(way * 1.8), 0.0, life);
    }
}

/// A step of a runic spell. False when it is drawn like those of the others.
pub(super) fn step(
    stage: &mut Stage,
    spell: SpellId,
    rune: Option<Rune>,
    area: &Area,
    target: Vec2,
) -> bool {
    let def = spell.runic_def(rune);
    let look = if rune.is_some() {
        def.look
    } else {
        Look::Slash
    };
    let middle = stage.map.to_screen(area.origin);
    match (spell, area.shape) {
        // Their picture is already there: only what they do each time is new.
        (SpellId::RunicHalo | SpellId::RunicCircle | SpellId::RunicSkyRain, _) => {
            for _ in 0..8 {
                let point = stage.point_in(area);
                let at = stage.map.to_screen(point);
                if spell == SpellId::RunicSkyRain {
                    stage.burst(look, at, 2, 45.0);
                } else {
                    let speed = Vec2::new(0.0, stage.between(14.0, 34.0));
                    let life = stage.between(0.35, 0.6);
                    stage.emit(look, at, speed, 0.0, life);
                }
            }
        }
        (SpellId::RunicBarrier, _) => {
            for _ in 0..14 {
                let point = stage.point_in(area);
                let at = stage.map.to_screen(point);
                stage.burst(Look::Stone, at, 1, 40.0);
            }
        }
        (SpellId::RunicTidalPull, Shape::Cone { length, angle }) => {
            // What is far comes near, before the blow.
            for _ in 0..34 {
                let turn = (stage.rng.0.unit() - 0.5) * angle.to_radians();
                let way = Vec2::from_angle(turn).rotate(area.direction);
                let start = stage.map.to_screen(area.origin + way * length);
                let end = stage.map.to_screen(area.origin + way * length * 0.4);
                let life = stage.between(0.22, 0.34);
                stage.emit(look, start + Vec2::Y * 6.0, (end - start) / life, 0.0, life);
            }
            blade(stage, look, area, length, angle);
        }
        (_, Shape::Cone { length, angle }) => blade(stage, look, area, length, angle),
        (SpellId::RunicCataclysm, Shape::Line { length, width }) => {
            sweep(stage, look, area, length, width, 0.12);
            for share in [0.2, 0.5, 0.8] {
                let at = stage
                    .map
                    .to_screen(area.origin + area.direction * length * share);
                blast(stage, look, at, width * 0.6);
            }
        }
        (_, Shape::Line { length, width }) => sweep(stage, look, area, length, width, 0.22),
        (_, Shape::Path { length, width }) => sweep(stage, look, area, length, width, 0.1),
        (_, Shape::Circle { radius }) => blast(stage, look, middle, radius),
        (SpellId::RunicFury | SpellId::RunicExplosiveArrows, _) => {
            stage.wave(look, target, 1.4);
            stage.rise(look, target, 16);
        }
        _ => return false,
    }
    true
}
