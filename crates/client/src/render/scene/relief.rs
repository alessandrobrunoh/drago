//! The shape of the ground: flat land, floors with curved edges, cliffs, the
//! rock under the island and the stairs. The rules decide where a floor ends
//! ([`Map::floors`]): the edges drawn here are those same curves.

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

use super::{ground::Layer, step};
use crate::{
    config::MAP_SEED,
    world::{
        grid::{Map, Slope, Tile},
        heights::{Blend, FLOOR, HIGHEST},
        random::layered_noise,
    },
};

/// Parts in which the side of a tile is cut where the ground is not flat.
const CUTS: usize = 6;
/// Steps of a staircase in each tile.
const TREADS: usize = 3;
/// Metres of rock under the land that ends in the void.
const HANGS: f32 = 6.0;
/// Rows of points on a cliff, from the edge to the foot.
const ROWS: usize = 4;

/// Triangles of a piece of ground.
///
/// The first texture coordinate is the [`Layer`] of a side, or less than zero for
/// what is seen from above, whose look comes from the map. The second one goes
/// from 0 at the top of a side to 1 at its foot. For what is seen from above it
/// is how near a higher floor is, up to 1 at the foot of its cliff. On a tread of
/// a staircase it goes from 0 at the back to 1 at the front.
#[derive(Default)]
pub struct Relief {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    looks: Vec<[f32; 2]>,
    indices: Vec<u32>,
}

/// A point inside a tile, with what is known there.
#[derive(Clone, Copy)]
struct Spot {
    inside: Vec2,
    /// Floors, with their fraction: see [`Map::floors`].
    floor: f32,
    /// How much of it is land. The void begins below a half.
    land: f32,
}

impl Spot {
    fn mix(self, other: Self, part: f32) -> Self {
        Self {
            inside: self.inside.lerp(other.inside, part),
            floor: self.floor.lerp(other.floor, part),
            land: self.land.lerp(other.land, part),
        }
    }
}

/// Keeps the part of a convex shape where `value` is not negative. Gives back
/// the cut too, if there is one.
fn cut(shape: &[Spot], value: impl Fn(&Spot) -> f32) -> (Vec<Spot>, Option<[Spot; 2]>) {
    let mut kept = Vec::with_capacity(shape.len() + 1);
    let mut edge = Vec::new();
    for (index, a) in shape.iter().enumerate() {
        let b = &shape[(index + 1) % shape.len()];
        let (from, to) = (value(a), value(b));
        if from >= 0.0 {
            kept.push(*a);
        }
        if (from >= 0.0) != (to >= 0.0) {
            let middle = a.mix(*b, from / (from - to));
            kept.push(middle);
            edge.push(middle);
        }
    }
    let edge = <[Spot; 2]>::try_from(edge).ok();
    (kept, edge)
}

/// The land and the void on a tile and around it.
fn land(map: &Map, at: IVec2) -> Blend {
    Blend([-1, 0, 1].map(|y| {
        [-1, 0, 1].map(|x| {
            let tile = map.tile(at + IVec2::new(x, y));
            f32::from(u8::from(tile.is_some_and(|tile| !tile.is_void())))
        })
    }))
}

/// How far the rock comes out of a cliff at a point of the ground, in metres.
fn bulge(at: Vec2, down: f32) -> f32 {
    let wave = layered_noise(
        MAP_SEED ^ 41,
        (at.x + down * 1.7) * 1.3,
        (at.y - down * 1.1) * 1.3,
    );
    wave - 0.45
}

impl Relief {
    /// Every tile of a list.
    pub fn of(map: &Map, tiles: &[(IVec2, Tile)]) -> Self {
        let mut relief = Self::default();
        for &(at, tile) in tiles {
            relief.add(map, at, tile);
        }
        relief
    }

    pub fn is_empty(&self) -> bool {
        self.positions.is_empty()
    }

    fn add(&mut self, map: &Map, at: IVec2, tile: Tile) {
        if let Some(slope) = tile.stairs() {
            self.stairs(map, at, tile, slope);
            return;
        }
        let land = land(map, at);
        let parts = land.0.as_flattened();
        if parts.iter().all(|part| *part == 0.0) {
            return;
        }
        if map.is_flat(at) && parts.iter().all(|part| *part == 1.0) {
            let height = f32::from(tile.height()) * step();
            self.top(
                [Vec2::ZERO, Vec2::Y, Vec2::ONE, Vec2::X].map(|corner| at.as_vec2() + corner),
                [height; 4],
            );
            return;
        }
        self.carve(at, map.floors(at), land);
    }

    /// A tile where floors or land end, cut along their curves.
    fn carve(&mut self, at: IVec2, floors: Blend, land: Blend) {
        let spot = |x: usize, y: usize| {
            let inside = Vec2::new(x as f32, y as f32) / CUTS as f32;
            Spot {
                inside,
                floor: floors.at(inside),
                land: land.at(inside),
            }
        };
        for y in 0..CUTS {
            for x in 0..CUTS {
                let [a, b, c, d] = [
                    spot(x, y),
                    spot(x, y + 1),
                    spot(x + 1, y + 1),
                    spot(x + 1, y),
                ];
                for shape in [[a, b, c], [a, c, d]] {
                    let (shape, coast) = cut(&shape, |spot| spot.land - 0.5);
                    if shape.len() < 3 {
                        continue;
                    }
                    self.floors(at, &shape, floors);
                    if let Some(ends) = coast {
                        let foot = |_: f32| -HANGS;
                        self.side(at, ends, |spot| -land.slope(spot.inside), foot);
                    }
                }
            }
        }
    }

    /// The floors over a small shape, with the cliffs between them.
    fn floors(&mut self, at: IVec2, shape: &[Spot], floors: Blend) {
        let mut rest = shape.to_vec();
        for floor in 0..=HIGHEST / FLOOR {
            let (above, edge) = cut(&rest, |spot| spot.floor - (f32::from(floor) + 0.5));
            let (own, _) = cut(&rest, |spot| f32::from(floor) + 0.5 - spot.floor);
            let height = f32::from(floor * FLOOR) * step();
            if own.len() >= 3 {
                self.fan(at, &own, height, f32::from(floor));
            }
            if let Some(ends) = edge {
                let ends = ends.map(|spot| Spot {
                    floor: f32::from(floor) + 1.0,
                    ..spot
                });
                self.side(at, ends, |spot| -floors.slope(spot.inside), |_| height);
            }
            if above.len() < 3 {
                return;
            }
            rest = above;
        }
    }

    fn fan(&mut self, at: IVec2, shape: &[Spot], height: f32, floor: f32) {
        let first = self.positions.len() as u32;
        for spot in shape {
            let place = at.as_vec2() + spot.inside;
            self.positions.push([place.x, height, place.y]);
            self.normals.push([0.0, 1.0, 0.0]);
            let near = ((spot.floor - floor) * 2.0).clamp(0.0, 1.0);
            self.looks.push([-1.0, near]);
        }
        for third in 2..shape.len() as u32 {
            self.indices
                .extend([first, first + third - 1, first + third]);
        }
    }

    /// A cliff under a piece of edge. `foot` gives the height where it ends from
    /// the one where it begins.
    fn side(
        &mut self,
        at: IVec2,
        ends: [Spot; 2],
        way_out: impl Fn(&Spot) -> Vec2,
        foot: impl Fn(f32) -> f32,
    ) {
        let first = self.positions.len() as u32;
        let mut ends = ends.map(|spot| {
            let out = way_out(&spot).normalize_or(Vec2::ONE);
            (at.as_vec2() + spot.inside, out, spot.floor)
        });
        if ends[0].0.distance_squared(ends[1].0) < 1e-10 {
            return;
        }
        // Seen from outside, the first end is on the left.
        let along = ends[1].0 - ends[0].0;
        if along.perp_dot(ends[0].1 + ends[1].1) < 0.0 {
            ends.swap(0, 1);
        }
        for (place, out, floor) in ends {
            let top = floor.round() * f32::from(FLOOR) * step();
            let low = foot(top);
            let is_hanging = low < -1.0;
            for row in 0..=ROWS {
                let down = row as f32 / ROWS as f32;
                let shift = if row == 0 {
                    0.0
                } else if is_hanging {
                    // The rock gets thinner under the island.
                    -(down * down) * 2.2 + bulge(place, down * HANGS) * 0.9
                } else {
                    down * 0.16 + bulge(place, down) * 0.34
                };
                let spot = place + out * shift;
                self.positions
                    .push([spot.x, top + (low - top) * down, spot.y]);
                let rise = if is_hanging { -0.35 } else { 0.22 };
                let normal = Vec3::new(out.x, rise, out.y).normalize();
                self.normals.push(normal.to_array());
                self.looks.push([Layer::Cliff as u8 as f32, down]);
            }
        }
        let count = ROWS as u32 + 1;
        for row in 0..ROWS as u32 {
            let (a, b) = (first + row, first + count + row);
            self.indices.extend([a, a + 1, b + 1, a, b + 1, b]);
        }
    }

    /// Something flat and level, or tilted, seen from above. The corners go
    /// around it from the back one, by the left.
    fn top(&mut self, corners: [Vec2; 4], heights: [f32; 4]) {
        let first = self.positions.len() as u32;
        for (corner, height) in corners.into_iter().zip(heights) {
            self.positions.push([corner.x, height, corner.y]);
            self.normals.push([0.0, 1.0, 0.0]);
            self.looks.push([-1.0, 0.0]);
        }
        self.indices
            .extend([0, 1, 2, 0, 2, 3].map(|corner| first + corner));
    }

    /// A flat upright piece of masonry between two points, seen from the side
    /// where `out` goes.
    fn upright(&mut self, ends: [Vec2; 2], out: Vec2, top: f32, low: f32) {
        let [a, b] = if (ends[1] - ends[0]).perp_dot(out) < 0.0 {
            [ends[1], ends[0]]
        } else {
            ends
        };
        let first = self.positions.len() as u32;
        for (place, height, down) in [(a, top, 0.5), (a, low, 1.0), (b, low, 1.0), (b, top, 0.5)] {
            self.positions.push([place.x, height, place.y]);
            self.normals.push([out.x, 0.0, out.y]);
            self.looks.push([Layer::Masonry as u8 as f32, down]);
        }
        self.indices
            .extend([0, 1, 2, 0, 2, 3].map(|corner| first + corner));
    }

    fn stairs(&mut self, map: &Map, at: IVec2, tile: Tile, slope: Slope) {
        let (down, aside) = match slope {
            Slope::X => (Vec2::X, Vec2::Y),
            Slope::Y => (Vec2::Y, Vec2::X),
        };
        let corner = at.as_vec2();
        let low = f32::from(tile.height());
        let base = f32::from(tile.height() / FLOOR * FLOOR) * step();
        let height = |tread: f32| (low + 1.0 - (tread + 0.5) / TREADS as f32) * step();
        // The first tread is a little lower than the floor above.
        let above = map.tile(at - down.as_ivec2());
        if above.is_none_or(|above| above.stairs().is_none()) {
            self.upright([corner, corner + aside], down, height(-0.5), height(0.0));
        }
        for tread in 0..TREADS {
            let part = |line: usize| line as f32 / TREADS as f32;
            let (from, to) = (corner + down * part(tread), corner + down * part(tread + 1));
            let top = height(tread as f32);
            let corners = match slope {
                Slope::X => [from, from + aside, to + aside, to],
                Slope::Y => [from, to, to + aside, from + aside],
            };
            let first = self.looks.len();
            self.top(corners, [top; 4]);
            for (look, place) in self.looks[first..].iter_mut().zip(corners) {
                let front = (place - from).dot(down) * TREADS as f32;
                *look = [Layer::Masonry as u8 as f32, front];
            }
            self.upright([to, to + aside], down, top, height(tread as f32 + 1.0));
            for (side, way) in [(Vec2::ZERO, -aside), (aside, aside)] {
                let next = map.tile(at + way.as_ivec2());
                if next.is_none_or(|next| next.stairs().is_none()) {
                    self.upright([from + side, to + side], way, top, base);
                }
            }
        }
    }

    pub fn into_mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.looks)
        .with_inserted_indices(Indices::U32(self.indices))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::grid::Arena;

    fn plain() -> Map {
        let far = Vec2::splat(300.5);
        Map::open(
            Vec2::splat(5.5),
            Arena {
                center: far,
                radius: 14.0,
                chest: far,
                exits: [far; 2],
            },
        )
    }

    /// Every triangle turned as its points say, and how much ground it covers
    /// seen from above.
    fn check(relief: &Relief) -> f32 {
        let mut covered = 0.0;
        for corner in relief.indices.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|i| Vec3::from(relief.positions[corner[i] as usize]));
            let normal = (b - a).cross(c - a);
            let wanted = Vec3::from(relief.normals[corner[0] as usize]);
            if normal.length() > 1e-5 {
                assert!(normal.dot(wanted) > 0.0, "{a} {b} {c}: {normal} {wanted}");
            }
            // Whatever one can walk on, painted ground or masonry.
            if wanted == Vec3::Y {
                covered += normal.y / 2.0;
            }
        }
        covered
    }

    fn around(map: &Map, middle: IVec2, reach: i32) -> Relief {
        let mut relief = Relief::default();
        for y in -reach..=reach {
            for x in -reach..=reach {
                let at = middle + IVec2::new(x, y);
                relief.add(map, at, map.tile(at).unwrap());
            }
        }
        relief
    }

    #[test]
    fn a_plain_is_two_triangles_for_each_tile() {
        let relief = around(&plain(), IVec2::splat(50), 2);
        assert_eq!(relief.indices.len(), 25 * 6);
        assert!((check(&relief) - 25.0).abs() < 1e-3);
    }

    #[test]
    fn a_floor_has_no_holes_and_a_cliff_all_around() {
        let mut map = plain();
        for y in 48..53 {
            for x in 48..53 {
                map.tile_mut(IVec2::new(x, y)).unwrap().set_height(FLOOR);
            }
        }
        map.round_edges();
        let relief = around(&map, IVec2::splat(50), 5);
        // All the ground is there, on one floor or on the other.
        assert!((check(&relief) - 121.0).abs() < 0.01);
        assert!(relief.looks.iter().any(|look| look[0] >= 0.0));
        let top = relief.positions.iter().map(|at| at[1]).fold(0.0, f32::max);
        assert!((top - f32::from(FLOOR) * step()).abs() < 1e-4);
    }

    #[test]
    fn stairs_go_from_a_floor_to_the_next() {
        let mut map = plain();
        for (x, slope, height) in [(20, Slope::X, 1), (21, Slope::X, 0), (30, Slope::Y, 0)] {
            map.tile_mut(IVec2::new(x, 20))
                .unwrap()
                .set_stairs(slope, height);
        }
        for x in [20, 21, 30] {
            let at = IVec2::new(x, 20);
            let mut relief = Relief::default();
            relief.add(&map, at, map.tile(at).unwrap());
            assert!((check(&relief) - 1.0).abs() < 1e-3);
        }
    }
}
