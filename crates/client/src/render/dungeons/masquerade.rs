//! What is seen only in the palace of the masks: the mirror over who is about to
//! be robbed, the splinters of their face that fly to the boss, the glass that
//! breaks when a face changes, and the gold in the air.

use bevy::{platform::collections::HashMap, prelude::*, sprite::Anchor};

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
        DrawSet, Drawn, Shake, Zoom,
        atlas::{Atlas, Frame, Sheet, set_frame},
        frames,
    },
    state::AppState,
    world::{grid::Map, iso::LAYER_EFFECT, random::Rng},
};

/// Beyond the walls.
pub(super) const NIGHT: Color = Color::srgb_u8(28, 16, 44);

/// Seconds in which the face takes shape in the mirror: as long as the stare.
const STARE_TIME: f32 = 2.0;
/// Height of the mirror over the ground, in art pixels: above the name.
const MIRROR_HEIGHT: f32 = 76.0;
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
#[derive(Component)]
struct HandMirror {
    thief: Entity,
    of: Entity,
    age: f32,
}

/// A piece of a face, on its way to who steals it.
#[derive(Component)]
struct Splinter {
    row: usize,
    /// First picture of its turn.
    first: usize,
    from: Vec2,
    to: Vec2,
    thief: Entity,
    /// How far from the straight line it goes, in art pixels.
    bend: f32,
    age: f32,
}

#[derive(Component)]
struct Shatter(f32);

/// Gold dust that floats up. The place is on the screen.
#[derive(Component)]
struct Mote {
    from: Vec2,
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
            raise_mirrors,
            turn_mirrors,
            shed_splinters,
            fly,
            watch_faces,
            break_glass,
            shatter,
            glitter,
            float,
        )
            .chain()
            .in_set(DrawSet::Effects),
    );
}

/// The picture of a line at a part of its time, from 0 to 1.
fn frame_at(frames: &'static [Frame], part: f32) -> &'static Frame {
    let index = (part * frames.len() as f32) as usize;
    &frames[index.min(frames.len() - 1)]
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

fn raise_mirrors(
    mut commands: Commands,
    atlas: Res<Atlas>,
    stares: Query<(Entity, &Gaze), Changed<Gaze>>,
) {
    for (thief, gaze) in &stares {
        commands.spawn((
            HandMirror {
                thief,
                of: gaze.0,
                age: 0.0,
            },
            atlas.sprite(Sheet::Dungeons, &frames::THIEF_MIRROR[0][0]),
            // Until it has a place.
            Visibility::Hidden,
            DespawnOnExit(AppState::Playing),
        ));
    }
}

fn turn_mirrors(
    mut commands: Commands,
    time: Res<Time>,
    map: Res<Map>,
    zoom: Res<Zoom>,
    gazes: Query<&Gaze>,
    people: Query<&Drawn>,
    mut mirrors: Query<(
        Entity,
        &mut HandMirror,
        &mut Sprite,
        &mut Anchor,
        &mut Transform,
        &mut Visibility,
    )>,
) {
    for (entity, mut mirror, mut sprite, mut anchor, mut transform, mut visibility) in &mut mirrors
    {
        let is_on = gazes
            .get(mirror.thief)
            .is_ok_and(|gaze| gaze.0 == mirror.of);
        let (true, Ok(drawn)) = (is_on, people.get(mirror.of)) else {
            commands.entity(entity).despawn();
            continue;
        };
        mirror.age += time.delta_secs();
        let frame = frame_at(&frames::THIEF_MIRROR[0], mirror.age / STARE_TIME);
        set_frame(&mut sprite, &mut anchor, frame, false);
        // It drops from above, then hangs in the air.
        let drop = 26.0 * (1.0 - (mirror.age / 0.25).min(1.0)).powi(2);
        let sway = 1.5 * (mirror.age * 5.0).sin();
        let lift = Vec2::Y * (MIRROR_HEIGHT + drop + sway);
        let at = zoom.fit(map.to_screen(drawn.0) + lift);
        transform.translation = at.extend(LAYER_EFFECT + 1.0);
        visibility.set_if_neq(Visibility::Inherited);
    }
}

/// From who is stared at to who stares: everybody sees who is next.
fn shed_splinters(
    mut commands: Commands,
    time: Res<Time>,
    atlas: Res<Atlas>,
    gazes: Query<(Entity, &Gaze)>,
    people: Query<&Drawn>,
    mut wait: Local<f32>,
    mut count: Local<usize>,
    mut dice: Local<Dice>,
) {
    *wait -= time.delta_secs();
    if *wait > 0.0 {
        return;
    }
    *wait = SPLINTER_PAUSE;
    for (thief, gaze) in &gazes {
        let Ok([from, to]) = people.get_many([gaze.0, thief]) else {
            continue;
        };
        *count += 1;
        // Glass, sometimes gold, and now and then a whole small mask.
        let row = match *count % 7 {
            0 => 2,
            2 | 5 => 1,
            _ => 0,
        };
        let first = (dice.0.unit() * 8.0) as usize;
        commands.spawn((
            Splinter {
                row,
                first,
                from: from.0,
                to: to.0,
                thief,
                bend: dice.between(-14.0, 14.0),
                age: 0.0,
            },
            atlas.sprite(Sheet::Dungeons, &frames::THIEF_SHARDS[row][first % 8]),
            Visibility::Hidden,
            DespawnOnExit(AppState::Playing),
        ));
    }
}

fn fly(
    mut commands: Commands,
    time: Res<Time>,
    map: Res<Map>,
    zoom: Res<Zoom>,
    people: Query<&Drawn>,
    mut splinters: Query<(
        Entity,
        &mut Splinter,
        &mut Sprite,
        &mut Anchor,
        &mut Transform,
        &mut Visibility,
    )>,
) {
    /// Pictures of its turn in a second.
    const SPIN: f32 = 14.0;
    for (entity, mut splinter, mut sprite, mut anchor, mut transform, mut visibility) in
        &mut splinters
    {
        splinter.age += time.delta_secs();
        let part = splinter.age / SPLINTER_TIME;
        if part >= 1.0 {
            commands.entity(entity).despawn();
            continue;
        }
        if let Ok(drawn) = people.get(splinter.thief) {
            splinter.to = drawn.0;
        }
        let frames = &frames::THIEF_SHARDS[splinter.row];
        let turn = splinter.first + (splinter.age * SPIN) as usize;
        set_frame(
            &mut sprite,
            &mut anchor,
            &frames[turn % frames.len()],
            false,
        );
        // Slow at first, then drawn in. From one face to the other.
        let (from, to) = (map.to_screen(splinter.from), map.to_screen(splinter.to));
        let from = from + Vec2::Y * 24.0;
        let to = to + Vec2::Y * 32.0;
        let side = (to - from).normalize_or_zero().perp();
        let arch = (part * std::f32::consts::PI).sin() * splinter.bend;
        let at = from.lerp(to, part * part) + side * arch;
        transform.translation = zoom.fit(at).extend(LAYER_EFFECT);
        visibility.set_if_neq(Visibility::Inherited);
    }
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
    mut commands: Commands,
    atlas: Res<Atlas>,
    map: Res<Map>,
    zoom: Res<Zoom>,
    player: Single<&Drawn, With<LocalPlayer>>,
    mut changes: MessageReader<FaceChanged>,
    mut shake: ResMut<Shake>,
) {
    for change in changes.read() {
        let at = zoom.fit(map.to_screen(change.0) + Vec2::Y * 20.0);
        commands.spawn((
            Shatter(0.0),
            atlas.sprite(Sheet::Dungeons, &frames::THIEF_BURST[0][0]),
            Transform::from_translation(at.extend(LAYER_EFFECT + 2.0)),
            DespawnOnExit(AppState::Playing),
        ));
        if player.0.distance(change.0) < SHAKE_REACH {
            shake.add(0.45);
        }
    }
}

fn shatter(
    mut commands: Commands,
    time: Res<Time>,
    mut bursts: Query<(Entity, &mut Shatter, &mut Sprite, &mut Anchor)>,
) {
    for (entity, mut burst, mut sprite, mut anchor) in &mut bursts {
        burst.0 += time.delta_secs();
        if burst.0 >= SHATTER_TIME {
            commands.entity(entity).despawn();
            continue;
        }
        let frame = frame_at(&frames::THIEF_BURST[0], burst.0 / SHATTER_TIME);
        set_frame(&mut sprite, &mut anchor, frame, false);
    }
}

/// Dust of gold in the light of the candles, around who is in the palace.
fn glitter(
    mut commands: Commands,
    time: Res<Time>,
    atlas: Res<Atlas>,
    map: Res<Map>,
    player: Single<(&Position, &Drawn), With<LocalPlayer>>,
    mut wait: Local<f32>,
    mut dice: Local<Dice>,
) {
    let (position, drawn) = *player;
    let slot = Slot::at(position.0);
    if slot.is_none_or(|slot| slot.dungeon() != DungeonId::Masquerade) {
        return;
    }
    *wait -= time.delta_secs();
    if *wait > 0.0 {
        return;
    }
    *wait = MOTE_PAUSE;
    let away = Vec2::new(dice.between(-230.0, 230.0), dice.between(-140.0, 110.0));
    let from = map.to_screen(drawn.0) + away;
    commands.spawn((
        Mote {
            from,
            drift: dice.between(-9.0, 9.0),
            age: 0.0,
        },
        atlas.sprite(Sheet::Effects, &frames::SPARKS[Look::Light as usize][3]),
        Transform::from_translation(from.extend(LAYER_EFFECT - 1.0)),
        DespawnOnExit(AppState::Playing),
    ));
}

fn float(
    mut commands: Commands,
    time: Res<Time>,
    zoom: Res<Zoom>,
    mut motes: Query<(Entity, &mut Mote, &mut Sprite, &mut Anchor, &mut Transform)>,
) {
    let frames = &frames::SPARKS[Look::Light as usize];
    for (entity, mut mote, mut sprite, mut anchor, mut transform) in &mut motes {
        mote.age += time.delta_secs();
        let part = mote.age / MOTE_TIME;
        if part >= 1.0 {
            commands.entity(entity).despawn();
            continue;
        }
        // It lights up and goes out again. The last picture is the smallest.
        let light = (part * std::f32::consts::PI).sin();
        let index = if light > 0.75 { 2 } else { 3 };
        set_frame(&mut sprite, &mut anchor, &frames[index], false);
        let sway = (part * 7.0).sin() * mote.drift;
        let at = mote.from + Vec2::new(sway, part * 26.0);
        transform.translation = zoom.fit(at).extend(LAYER_EFFECT - 1.0);
    }
}
