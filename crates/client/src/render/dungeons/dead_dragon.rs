//! What is seen only inside the dead dragon. Before each beat of the heart the
//! veins of the floor light up, then a ring of fire leaves it. Both ask the map
//! the same question as the rules: where they are missing, one is safe.

use std::f32::consts::TAU;

use bevy::{prelude::*, sprite::Anchor};

use crate::{
    combat::{
        cast::{ActiveSpell, Casting},
        definition::SpellDef,
        projectile::front,
    },
    render::{
        DrawSet, Shake, Zoom,
        atlas::{Atlas, Frame, Sheet, set_frame},
        frames, snapped,
    },
    state::AppState,
    world::{
        grid::{Map, Prop, Tile, tile_center, tile_of},
        iso::LAYER_GROUND_SIGNAL,
    },
};

/// Beyond the walls.
pub(super) const NIGHT: Color = Color::srgb_u8(38, 12, 28);

/// Flames around the whole ring. Fewer are drawn while it is small.
const FLAMES: usize = 128;
/// Frames of a flame shown each second.
const FLAME_SPEED: f32 = 14.0;
/// Tiles behind the wave where the veins still have each of the lower lights.
const AFTERGLOW: [f32; 3] = [6.0, 3.5, 1.5];

/// A sprite of the pool of the veins and of the flames.
#[derive(Component)]
struct Blaze;

/// The tiles that a wave from this point can reach.
struct Reach {
    origin: Vec2,
    tiles: Vec<Vein>,
}

struct Vein {
    at: Vec2,
    distance: f32,
    variant: usize,
}

pub(super) fn build(app: &mut App) {
    app.add_systems(Update, draw_beats.in_set(DrawSet::Effects));
}

/// Whether fire burns there: neither on walls nor under tall furniture.
fn burns(map: &Map, origin: Vec2, at: Vec2) -> bool {
    let is_bare =
        |tile: Tile| !tile.is_void() && !tile.is_wall() && !tile.prop().is_some_and(Prop::is_tall);
    map.tile_at(at).is_some_and(is_bare) && !map.is_sheltered(origin, at)
}

fn reach(map: &Map, origin: Vec2, range: f32) -> Reach {
    let center = tile_of(origin);
    let far = range.ceil() as i32;
    let tiles = (-far..=far)
        .flat_map(|y| (-far..=far).map(move |x| center + IVec2::new(x, y)))
        .filter_map(|tile| {
            let at = tile_center(tile);
            let distance = origin.distance(at);
            (distance <= range && burns(map, origin, at)).then(|| Vein {
                at,
                distance,
                variant: map.tile(tile).map_or(0, Tile::variant),
            })
        })
        .collect();
    Reach { origin, tiles }
}

/// Light of a vein, from 0 to 3, when the wave has this radius. It is off some
/// tiles behind it.
fn light(distance: f32, radius: f32) -> Option<usize> {
    let behind = radius - distance;
    if behind < 0.0 {
        return Some(AFTERGLOW.len());
    }
    AFTERGLOW.iter().rposition(|far| behind < *far)
}

/// The flames of a wave, each one where the wave hits.
fn ring(map: &Map, origin: Vec2, radius: f32, time: f32) -> Vec<(Vec3, &'static Frame)> {
    let step = match radius {
        r if r < 2.5 => 4,
        r if r < 5.0 => 2,
        _ => 1,
    };
    let crest = &frames::CREST[0];
    (0..FLAMES)
        .step_by(step)
        .filter_map(|index| {
            let turn = Vec2::from_angle(index as f32 / FLAMES as f32 * TAU);
            let at = origin + turn * radius;
            burns(map, origin, at).then(|| {
                let frame = (time * FLAME_SPEED) as usize + index * 5;
                // In front of who stands on the same line.
                let place = map.to_screen(at).extend(map.depth(at) + 0.02);
                (place, &crest[frame % crest.len()])
            })
        })
        .collect()
}

fn draw_beats(
    mut commands: Commands,
    atlas: Res<Atlas>,
    (map, zoom): (Res<Map>, Res<Zoom>),
    mut shake: ResMut<Shake>,
    casts: Query<&Casting>,
    waves: Query<Ref<ActiveSpell>>,
    mut known: Local<Vec<Reach>>,
    mut pictures: Local<Vec<(Vec3, &'static Frame)>>,
    mut pool: Query<(&mut Transform, &mut Sprite, &mut Anchor, &mut Visibility), With<Blaze>>,
) {
    if map.is_changed() {
        known.clear();
    }
    pictures.clear();
    let mut show_veins = |origin: Vec2, def: &SpellDef, light: &dyn Fn(f32) -> Option<usize>| {
        // The heart never moves: its tiles are looked for only once.
        let index = known
            .iter()
            .position(|reach| reach.origin == origin)
            .unwrap_or_else(|| {
                known.push(reach(&map, origin, def.range));
                known.len() - 1
            });
        for vein in &known[index].tiles {
            if let Some(light) = light(vein.distance) {
                let place = snapped(&map, vein.at).extend(LAYER_GROUND_SIGNAL - 0.5);
                pictures.push((place, &frames::VEINS[light][vein.variant]));
            }
        }
    };
    for cast in &casts {
        let def = cast.spell.def();
        if front(def, 0.0).is_some() {
            let light = ((cast.progress() * 4.0) as usize).min(3);
            show_veins(cast.aim.origin, def, &|_| Some(light));
        }
    }
    let mut flames = Vec::new();
    for wave in &waves {
        let def = wave.spell.def();
        let Some(radius) = front(def, wave.elapsed) else {
            continue;
        };
        if wave.is_added() {
            shake.add(0.5);
        }
        show_veins(wave.aim.origin, def, &|distance| light(distance, radius));
        // At the end of its way it is gone, even if the server still has to say.
        if radius < def.range {
            flames.extend(ring(&map, wave.aim.origin, radius, wave.elapsed));
        }
    }
    pictures.append(&mut flames);

    let mut needed = pictures.iter();
    for (mut transform, mut sprite, mut anchor, mut visibility) in &mut pool {
        let Some(&(place, frame)) = needed.next() else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        let at = zoom.fit(place.truncate()).extend(place.z);
        transform.set_if_neq(Transform::from_translation(at));
        set_frame(&mut sprite, &mut anchor, frame, false);
    }
    for &(place, frame) in needed {
        commands.spawn((
            Blaze,
            atlas.sprite(Sheet::Dungeons, frame),
            Transform::from_translation(place),
            DespawnOnExit(AppState::Playing),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn veins_go_dark_behind_the_wave() {
        assert_eq!(light(5.0, 4.0), Some(3));
        assert_eq!(light(5.0, 6.0), Some(2));
        assert_eq!(light(5.0, 8.0), Some(1));
        assert_eq!(light(5.0, 10.0), Some(0));
        assert_eq!(light(5.0, 12.0), None);
    }
}
