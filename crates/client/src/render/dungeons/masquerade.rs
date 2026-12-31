//! What is seen only in the palace of the masks: the mirror over who is about to
//! be robbed, the splinters of their face that fly to the boss, the glass that
//! breaks when a face changes, and the gold in the air.

use std::f32::consts::{PI, TAU};

use bevy::{platform::collections::HashMap, prelude::*};

use crate::{
    actors::{ActorKind, Position},
    combat::definition::Look,
    dungeons::{
        DungeonId, Slot,
        masquerade::{Gaze, Guise},
    },
    input::Notice,
    online::LocalPlayer,
    render::{
        DrawSet, Drawn, Shake,
        scene::{
            effects::{Canvas, Dab, across, forms::Form, strokes::Stroke, upwards},
            stand, view_direction,
        },
    },
    world::{grid::Map, random::Rng},
};

/// Beyond the walls.
pub(super) const NIGHT: Color = Color::srgb_u8(28, 16, 44);

/// Seconds in which the face takes shape in the mirror: as long as the stare.
const STARE_TIME: f32 = 2.0;
/// Metres of the mirror over the ground, above the name, and half of its size.
const MIRROR_HEIGHT: f32 = 3.4;
const MIRROR_HALF: f32 = 0.62;
/// Seconds between two splinters, and seconds that each one flies.
const SPLINTER_PAUSE: f32 = 0.07;
const SPLINTER_TIME: f32 = 0.7;
const SHATTER_TIME: f32 = 0.55;
/// Tiles at which a mirror that breaks shakes the camera.
const SHAKE_REACH: f32 = 9.0;
/// Seconds between two motes of gold, and seconds that each one floats.
const MOTE_PAUSE: f32 = 0.22;
const MOTE_TIME: f32 = 2.6;

/// Somebody has just taken a face, or lost it.
#[derive(Message, Clone, Copy, Debug)]
pub struct FaceChanged(pub Vec2);

/// The mirror over who is being stared at.
struct HandMirror {
    thief: Entity,
    of: Entity,
    age: f32,
}

/// What a face is broken into.
#[derive(Clone, Copy)]
enum Piece {
    Glass,
    Gold,
    /// A whole small mask.
    Mask,
}

/// A piece of a face, on its way to who steals it.
struct Splinter {
    piece: Piece,
    from: Vec2,
    to: Vec2,
    thief: Entity,
    /// Metres from the straight line, across the view.
    bend: f32,
    /// Where its turn starts.
    turn: f32,
    age: f32,
}

/// A mirror that breaks.
struct Shatter {
    at: Vec2,
    turn: f32,
    age: f32,
}

/// Gold dust that floats up.
struct Mote {
    from: Vec3,
    drift: f32,
    age: f32,
}

/// Only for what is seen.
struct Dice(Rng);

impl Default for Dice {
    fn default() -> Self {
        Self(Rng::new(0x3A5C))
    }
}

impl Dice {
    fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.0.unit()
    }
}

pub(super) fn build(app: &mut App) {
    app.add_message::<FaceChanged>().add_systems(
        Update,
        (
            warn,
            hold_mirrors,
            shed_splinters,
            watch_faces,
            break_glass,
            glitter,
        )
            .chain()
            .in_set(DrawSet::Effects),
    );
}

/// The player knows whose face is next.
fn warn(
    stares: Query<&Gaze, Changed<Gaze>>,
    player: Single<Entity, With<LocalPlayer>>,
    mut notices: MessageWriter<Notice>,
) {
    if stares.iter().any(|gaze| gaze.0 == *player) {
        notices.write(Notice("Il Senza Volto ti sta guardando"));
    }
}

fn hold_mirrors(
    (time, map): (Res<Time>, Res<Map>),
    mut canvas: ResMut<Canvas>,
    stares: Query<(Entity, &Gaze), Changed<Gaze>>,
    gazes: Query<&Gaze>,
    people: Query<&Drawn>,
    mut mirrors: Local<Vec<HandMirror>>,
) {
    for (thief, gaze) in &stares {
        let is_same = |mirror: &HandMirror| mirror.thief == thief && mirror.of == gaze.0;
        if !mirrors.iter().any(is_same) {
            mirrors.push(HandMirror {
                thief,
                of: gaze.0,
                age: 0.0,
            });
        }
    }
    mirrors.retain_mut(|mirror| {
        let is_on = gazes
            .get(mirror.thief)
            .is_ok_and(|gaze| gaze.0 == mirror.of);
        let (true, Ok(drawn)) = (is_on, people.get(mirror.of)) else {
            return false;
        };
        mirror.age += time.delta_secs();
        paint_mirror(&mut canvas, stand(&map, drawn.0), mirror.age);
        true
    });
}

/// A frame of gold, its glass, and the face that takes shape in it.
fn paint_mirror(canvas: &mut Canvas, feet: Vec3, age: f32) {
    // It drops from above, then hangs in the air.
    let drop = 1.15 * (1.0 - (age / 0.25).min(1.0)).powi(2);
    let sway = 0.07 * (age * 5.0).sin();
    let at = feet + Vec3::Y * (MIRROR_HEIGHT + drop + sway);
    let frame = Dab::new(Stroke::Mirror, Look::Light).pull(0.32);
    canvas.face(frame, at, Vec2::splat(MIRROR_HALF), 0.0);

    // The glass is in the upper part of the picture, over the grip.
    let middle = at + upwards() * 0.32 * MIRROR_HALF;
    let glass = Dab::new(Stroke::Disc, Look::Slash).pull(0.2);
    canvas.face(glass, middle, Vec2::new(0.46, 0.5) * MIRROR_HALF, 0.0);
    let face = Dab::new(Stroke::Mask, Look::Slash)
        .age((age / STARE_TIME).min(1.0))
        .pull(0.26);
    canvas.face(face, middle, Vec2::new(0.33, 0.38) * MIRROR_HALF, 0.0);
    let shine = Dab::new(Stroke::Needle, Look::Frost).pull(0.3);
    let corner = middle + (upwards() * 0.22 - across() * 0.24) * MIRROR_HALF;
    canvas.face(shine, corner, Vec2::new(0.17, 0.05) * MIRROR_HALF, 0.8);
}

/// From who is stared at to who stares: everybody sees who is next.
fn shed_splinters(
    (time, map): (Res<Time>, Res<Map>),
    mut canvas: ResMut<Canvas>,
    gazes: Query<(Entity, &Gaze)>,
    people: Query<&Drawn>,
    mut splinters: Local<Vec<Splinter>>,
    (mut wait, mut count): (Local<f32>, Local<usize>),
    mut dice: Local<Dice>,
) {
    *wait = (*wait - time.delta_secs()).max(0.0);
    if *wait <= 0.0 && !gazes.is_empty() {
        *wait = SPLINTER_PAUSE;
        for (thief, gaze) in &gazes {
            let Ok([from, to]) = people.get_many([gaze.0, thief]) else {
                continue;
            };
            *count += 1;
            // Glass, sometimes gold, and now and then a whole small mask.
            let piece = match *count % 7 {
                0 => Piece::Mask,
                2 | 5 => Piece::Gold,
                _ => Piece::Glass,
            };
            splinters.push(Splinter {
                piece,
                from: from.0,
                to: to.0,
                thief,
                bend: dice.between(-0.41, 0.41),
                turn: dice.between(0.0, TAU),
                age: 0.0,
            });
        }
    }
    splinters.retain_mut(|splinter| {
        splinter.age += time.delta_secs();
        if splinter.age >= SPLINTER_TIME {
            return false;
        }
        if let Ok(drawn) = people.get(splinter.thief) {
            splinter.to = drawn.0;
        }
        paint_splinter(&mut canvas, &map, splinter);
        true
    });
}

fn paint_splinter(canvas: &mut Canvas, map: &Map, splinter: &Splinter) {
    /// Radians in a second.
    const SPIN: f32 = 11.0;
    let part = splinter.age / SPLINTER_TIME;
    // Slow at first, then drawn in. From one face to the other.
    let from = stand(map, splinter.from) + Vec3::Y * 1.07;
    let to = stand(map, splinter.to) + Vec3::Y * 1.43;
    let side = view_direction().cross(to - from).normalize_or_zero();
    let arch = (part * PI).sin() * splinter.bend;
    let at = from.lerp(to, part * part) + side * arch;
    let turn = splinter.turn + splinter.age * SPIN;
    let look = match splinter.piece {
        Piece::Glass => Look::Frost,
        Piece::Gold => Look::Light,
        Piece::Mask => {
            let dab = Dab::new(Stroke::Mask, Look::Slash).age(1.0).pull(0.3);
            canvas.face(dab, at, Vec2::splat(0.18), turn);
            return;
        }
    };
    canvas.solid(Form::Shard, look, shard(at, turn, 0.3), 0.8, 0.0);
}

/// Where a piece of glass is while it turns.
fn shard(at: Vec3, turn: f32, size: f32) -> Transform {
    Transform::from_translation(at)
        .with_rotation(Quat::from_rotation_y(turn) * Quat::from_rotation_x(turn * 0.7))
        .with_scale(Vec3::splat(size))
}

/// Notices each face that changes. One that goes away with who had it counts
/// too: the copies end so.
fn watch_faces(
    thieves: Query<(Entity, &ActorKind, &Drawn, &Guise)>,
    others: Query<&Drawn>,
    mut worn: Local<HashMap<Entity, Vec2>>,
    mut changes: MessageWriter<FaceChanged>,
) {
    let is_thief = |kind: ActorKind| matches!(kind, ActorKind::Faceless | ActorKind::Reflection);
    let now: HashMap<Entity, Vec2> = thieves
        .iter()
        .filter(|(_, kind, ..)| is_thief(**kind))
        .map(|(entity, _, drawn, _)| (entity, drawn.0))
        .collect();
    for (entity, at) in &now {
        if !worn.contains_key(entity) {
            changes.write(FaceChanged(*at));
        }
    }
    for (entity, at) in worn.iter() {
        if !now.contains_key(entity) {
            let at = others.get(*entity).map_or(*at, |drawn| drawn.0);
            changes.write(FaceChanged(at));
        }
    }
    *worn = now;
}

fn break_glass(
    (time, map): (Res<Time>, Res<Map>),
    mut canvas: ResMut<Canvas>,
    player: Single<&Drawn, With<LocalPlayer>>,
    mut changes: MessageReader<FaceChanged>,
    mut shake: ResMut<Shake>,
    mut bursts: Local<Vec<Shatter>>,
    mut dice: Local<Dice>,
) {
    for change in changes.read() {
        bursts.push(Shatter {
            at: change.0,
            turn: dice.between(0.0, TAU),
            age: 0.0,
        });
        if player.0.distance(change.0) < SHAKE_REACH {
            shake.add(0.45);
        }
    }
    bursts.retain_mut(|burst| {
        burst.age += time.delta_secs();
        if burst.age >= SHATTER_TIME {
            return false;
        }
        paint_burst(&mut canvas, stand(&map, burst.at), burst);
        true
    });
}

/// A star, a thin ring and the glass that flies away in front of the camera.
fn paint_burst(canvas: &mut Canvas, feet: Vec3, burst: &Shatter) {
    const SHARDS: usize = 8;
    let part = burst.age / SHATTER_TIME;
    let middle = feet + Vec3::Y * 0.9;
    if part < 0.35 {
        let star = Dab::new(Stroke::Spikes, Look::Frost)
            .age(part / 0.35)
            .pull(0.9);
        canvas.face(star, middle, Vec2::splat(1.1), burst.turn);
    }
    let ring = Dab::new(Stroke::Ring, Look::Slash)
        .measure(1.2)
        .age(part)
        .pull(0.8);
    canvas.face(ring, middle, Vec2::splat(1.2), 0.0);
    let far = 1.0 - (1.0 - part).powi(2);
    let gone = ((part - 0.6) / 0.4).max(0.0);
    for index in 0..SHARDS {
        let own = (index as f32 * 0.618).fract();
        let way = Vec2::from_angle(burst.turn + index as f32 / SHARDS as f32 * TAU);
        let out = across() * way.x + upwards() * way.y;
        // Towards the camera, not to go into the ground, and then down.
        let at = middle + out * far * (1.0 + 0.5 * own)
            - view_direction() * 0.4
            - Vec3::Y * 0.6 * part * part;
        let look = if index % 4 == 1 {
            Look::Light
        } else {
            Look::Frost
        };
        let place = shard(at, burst.turn + own * TAU + part * 6.0, 0.28 + 0.14 * own);
        canvas.solid(Form::Shard, look, place, 0.8, gone);
    }
}

/// Dust of gold in the light of the candles, around who is in the palace.
fn glitter(
    (time, map): (Res<Time>, Res<Map>),
    mut canvas: ResMut<Canvas>,
    player: Single<(&Position, &Drawn), With<LocalPlayer>>,
    mut motes: Local<Vec<Mote>>,
    mut wait: Local<f32>,
    mut dice: Local<Dice>,
) {
    let (position, drawn) = *player;
    let slot = Slot::at(position.0);
    if slot.is_none_or(|slot| slot.dungeon() != DungeonId::Masquerade) {
        motes.clear();
        return;
    }
    *wait -= time.delta_secs();
    if *wait <= 0.0 {
        *wait = MOTE_PAUSE;
        // As large as the screen: across it, and from its bottom to its top.
        let aside = Vec2::new(1.0, -1.0).normalize() * dice.between(-6.8, 6.8);
        let along = Vec2::new(-1.0, -1.0).normalize() * dice.between(-5.5, 4.3);
        motes.push(Mote {
            from: stand(&map, drawn.0 + aside + along) + Vec3::Y * 0.3,
            drift: dice.between(-0.27, 0.27),
            age: 0.0,
        });
    }
    motes.retain_mut(|mote| {
        mote.age += time.delta_secs();
        let part = mote.age / MOTE_TIME;
        if part >= 1.0 {
            return false;
        }
        // It lights up and goes out again.
        let half = 0.12 * (part * PI).sin();
        let sway = (part * 7.0).sin() * mote.drift;
        let at = mote.from + across() * sway + Vec3::Y * 1.15 * part;
        let dab = Dab::new(Stroke::Star, Look::Light).pull(0.1);
        canvas.face(dab, at, Vec2::splat(half), 0.0);
        true
    });
}
