//! What is seen only inside the dead dragon. Before each beat of the heart the
//! veins of the floor light up, then a ring of fire leaves it. Both ask the map
//! the same question as the rules: where they are missing, one is safe.

use std::f32::consts::TAU;

use bevy::prelude::*;

use crate::{
    combat::{
        cast::{ActiveSpell, Casting},
        definition::Look,
        projectile::front,
    },
    render::{
        DrawSet, Shake,
        scene::{
            effects::{Canvas, Dab, strokes::Stroke},
            stand,
        },
    },
    world::grid::{Map, Prop, Tile, tile_center, tile_of},
};

/// Beyond the walls.
pub(super) const NIGHT: Color = Color::srgb_u8(38, 12, 28);

/// Flames around the whole ring. Fewer are drawn while it is small.
const FLAMES: usize = 128;
/// Metres of burning ground behind the front of the wave.
const CREST: f32 = 0.55;
/// Tiles behind the wave where the veins still have each of the lower lights.
const AFTERGLOW: [f32; 3] = [6.0, 3.5, 1.5];

/// The tiles that a wave from this point can reach.
struct Reach {
    origin: Vec2,
    tiles: Vec<Vein>,
}

struct Vein {
    at: Vec2,
    distance: f32,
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
            (distance <= range && burns(map, origin, at)).then_some(Vein { at, distance })
        })
        .collect();
    Reach { origin, tiles }
}

/// The heart never moves: its tiles are looked for only once.
fn reach_of<'a>(known: &'a mut Vec<Reach>, map: &Map, origin: Vec2, range: f32) -> &'a Reach {
    let index = known
        .iter()
        .position(|reach| reach.origin == origin)
        .unwrap_or_else(|| {
            known.push(reach(map, origin, range));
            known.len() - 1
        });
    &known[index]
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

/// The cracks of the floor, with the light that each distance has.
fn paint_veins(
    canvas: &mut Canvas,
    map: &Map,
    reach: &Reach,
    light: impl Fn(f32) -> Option<usize>,
) {
    for vein in &reach.tiles {
        if let Some(light) = light(vein.distance) {
            let lit = (light + 1) as f32 / (AFTERGLOW.len() + 1) as f32;
            let dab = Dab::new(Stroke::Vein, Look::Fire).measure(lit);
            canvas.tile(dab, map, vein.at);
        }
    }
}

/// The front of a wave, each piece of it where the wave hits: a line of fire on
/// the ground, and low flames over it.
fn paint_wave(canvas: &mut Canvas, map: &Map, origin: Vec2, radius: f32) {
    let count = match radius {
        r if r < 2.5 => FLAMES / 4,
        r if r < 5.0 => FLAMES / 2,
        _ => FLAMES,
    };
    // Broken where something stops the fire.
    let mut line: Vec<[Vec3; 2]> = Vec::new();
    for index in 0..=count {
        let way = Vec2::from_angle(index as f32 / count as f32 * TAU);
        let at = origin + way * radius;
        let is_on = burns(map, origin, at);
        if is_on {
            let inner = origin + way * (radius - CREST).max(0.0);
            line.push([inner, at].map(|at| stand(map, at) + Vec3::Y * 0.05));
        }
        // The last point is the first one again.
        if is_on && index < count {
            let own = (index as f32 * 0.618).fract();
            let tall = 0.6 + 0.25 * own;
            let dab = Dab::new(Stroke::Flame, Look::Fire)
                .seed(own)
                .age(0.1)
                .pull(0.12);
            canvas.upright(dab, stand(map, at), tall * 0.4, tall);
        }
        if !is_on || index == count {
            if line.len() > 1 {
                let length = (line.len() - 1) as f32 / count as f32 * TAU * radius;
                let dab = Dab::new(Stroke::Crest, Look::Fire).measure((length * 0.09).ceil());
                canvas.belt(dab, &line);
            }
            line.clear();
        }
    }
}

fn draw_beats(
    map: Res<Map>,
    mut canvas: ResMut<Canvas>,
    mut shake: ResMut<Shake>,
    casts: Query<&Casting>,
    waves: Query<Ref<ActiveSpell>>,
    mut known: Local<Vec<Reach>>,
) {
    if map.is_changed() {
        known.clear();
    }
    for cast in &casts {
        let def = cast.spell.def();
        if front(def, 0.0).is_some() {
            let light = ((cast.progress() * 4.0) as usize).min(3);
            let reach = reach_of(&mut known, &map, cast.aim.origin, def.range);
            paint_veins(&mut canvas, &map, reach, |_| Some(light));
        }
    }
    for wave in &waves {
        let def = wave.spell.def();
        let Some(radius) = front(def, wave.elapsed) else {
            continue;
        };
        if wave.is_added() {
            shake.add(0.5);
        }
        let reach = reach_of(&mut known, &map, wave.aim.origin, def.range);
        paint_veins(&mut canvas, &map, reach, |distance| light(distance, radius));
        // At the end of its way it is gone, even if the server still has to say.
        if radius < def.range {
            paint_wave(&mut canvas, &map, wave.aim.origin, radius);
        }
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
