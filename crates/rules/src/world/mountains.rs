//! Raises hills and mountains in the open world: floors on top of each other,
//! each one with stairs that go down to the floor below.

use bevy::prelude::*;

use super::{
    grid::{Ground, Map, Slope, Zone, tile_center, tile_of},
    heights::{FLOOR, HIGHEST, square},
    random::{Rng, noise},
};
use crate::config::{CITY_RADIUS, WORLD_SIZE};

/// Each square of the world this large may have one mountain.
const SPACING: i32 = 44;
/// Places tried in each square before leaving it flat.
const TRIES: usize = 6;
/// Free ground around a mountain, before the trail or another mountain.
const MARGIN: f32 = 4.0;
/// Tiles from the core of the territory to the corners of its clearing, and a
/// way around it.
const PLOT_MARGIN: f32 = 20.0;
/// Narrowest strip between the edges of two floors: stairs and their landing.
const TERRACE: i32 = 4;
/// Stairs are this many tiles wide on each side of their middle.
const HALF_STAIRS: i32 = 1;
/// The hill that new players see from the north gate of the city, whatever the
/// seed.
const FIRST_HILL: (Vec2, f32) = (Vec2::new(6.0, -32.0), 7.5);

pub(super) fn raise(map: &mut Map, seed: u64) {
    let mut rng = Rng::new(seed ^ 0x71);
    let (offset, radius) = FIRST_HILL;
    let hill = Site {
        middle: tile_of(map.start + offset),
        radius,
        floors: 1,
    };
    if hill.is_free(map) {
        hill.build(map, seed);
    }
    let cells = WORLD_SIZE as i32 / SPACING;
    for corner in (0..cells).flat_map(|y| (0..cells).map(move |x| IVec2::new(x, y) * SPACING)) {
        let sites: [Site; TRIES] = std::array::from_fn(|_| Site::pick(map, corner, &mut rng));
        if let Some(site) = sites.iter().find(|site| site.is_free(map)) {
            site.build(map, seed);
        }
    }
}

/// Where a mountain could be, and how large.
struct Site {
    middle: IVec2,
    radius: f32,
    /// Zero where the ground should stay flat.
    floors: u8,
}

impl Site {
    fn pick(map: &Map, corner: IVec2, rng: &mut Rng) -> Self {
        let middle = corner
            + IVec2::new(
                rng.below(SPACING as usize) as i32,
                rng.below(SPACING as usize) as i32,
            );
        let zone = map.tile(middle).map_or(Zone::Meadow, |tile| tile.zone());
        let (chance, smallest, largest, most) = match zone {
            Zone::Meadow => (0.2, 6.0, 9.0, 2.0),
            Zone::Forest => (0.25, 7.0, 11.0, 2.0),
            Zone::Rocks => (0.6, 9.0, 21.0, 3.0),
            Zone::Ash => (0.25, 7.0, 11.0, 2.0),
        };
        let (exists, size) = (rng.unit() < chance, rng.unit());
        Self {
            middle,
            radius: smallest + (largest - smallest) * size,
            floors: if exists { 1 + (size * most) as u8 } else { 0 },
        }
    }

    /// Whether the ground is wild and flat, with room to walk around.
    fn is_free(&self, map: &Map) -> bool {
        let center = tile_center(self.middle);
        let reach = self.radius + MARGIN;
        let world = reach..WORLD_SIZE as f32 - reach;
        self.floors > 0
            && world.contains(&center.x)
            && world.contains(&center.y)
            && center.distance(map.start) > reach + CITY_RADIUS
            && center.distance(map.arena.center) > reach + map.arena.radius + 8.0
            // The clearing of the territory and the way around it stay flat.
            && map
                .plot
                .is_none_or(|plot| center.distance(plot.center) > reach + PLOT_MARGIN)
            && square(reach as i32)
                .filter(|offset| offset.as_vec2().length() <= reach)
                .filter_map(|offset| map.tile(self.middle + offset))
                .all(|tile| tile.ground() == Ground::Wild && !tile.is_uneven())
    }

    fn build(&self, map: &mut Map, seed: u64) {
        let mut below = Shape::everywhere(self);
        for floor in 0..self.floors.min(HIGHEST / FLOOR) {
            let shape = Shape::blob(self, floor, seed ^ 0x72, &below.shrunk(TERRACE));
            let flights: Vec<Flight> = [Slope::X, Slope::Y]
                .into_iter()
                .filter_map(|slope| Flight::find(&shape, slope, self.middle))
                .collect();
            if flights.is_empty() {
                break;
            }
            for at in shape.tiles() {
                if let Some(tile) = map.tile_mut(at) {
                    tile.set_height((floor + 1) * FLOOR);
                }
            }
            for flight in flights {
                flight.build(map, floor * FLOOR);
            }
            below = shape;
        }
        tidy_scenery(map, self);
    }
}

/// A set of tiles around the middle of a mountain.
struct Shape {
    middle: IVec2,
    reach: i32,
    inside: Vec<bool>,
}

impl Shape {
    fn new(middle: IVec2, reach: i32, is_inside: impl Fn(IVec2) -> bool) -> Self {
        Self {
            middle,
            reach,
            inside: square(reach).map(|at| is_inside(middle + at)).collect(),
        }
    }

    fn everywhere(site: &Site) -> Self {
        Self::new(site.middle, site.radius as i32 + 2 * TERRACE, |_| true)
    }

    /// A round shape with a few wide bumps, in one piece.
    fn blob(site: &Site, floor: u8, seed: u64, allowed: &Self) -> Self {
        let radius = site.radius * (1.0 - 0.25 * f32::from(floor));
        Self::new(site.middle, allowed.reach, |at| {
            let bumps = noise(seed, at.x as f32 / 8.0, at.y as f32 / 8.0);
            let far = (at - site.middle).as_vec2().length();
            allowed.contains(at) && far < radius * (0.65 + 0.7 * bumps).min(1.0)
        })
        .smoothed()
        .smoothed()
        .piece_around(site.middle)
        .without_holes()
    }

    /// Each tile does what most of those around it do: no thorns, no cracks.
    fn smoothed(&self) -> Self {
        Self::new(self.middle, self.reach, |at| {
            let around = square(1).filter(|offset| self.contains(at + *offset));
            around.count() >= 5
        })
    }

    fn contains(&self, at: IVec2) -> bool {
        let at = at - self.middle + self.reach;
        let side = 2 * self.reach + 1;
        let range = 0..side;
        range.contains(&at.x) && range.contains(&at.y) && self.inside[(at.y * side + at.x) as usize]
    }

    fn tiles(&self) -> impl Iterator<Item = IVec2> {
        square(self.reach)
            .map(|offset| self.middle + offset)
            .filter(|at| self.contains(*at))
    }

    fn shrunk(&self, by: i32) -> Self {
        Self::new(self.middle, self.reach, |at| {
            square(by)
                .filter(|offset| offset.length_squared() <= by * (by + 1))
                .all(|offset| self.contains(at + offset))
        })
    }

    /// Low ground closed in by the shape could never be reached.
    fn without_holes(&self) -> Self {
        let outside = Self::new(self.middle, self.reach, |at| !self.contains(at))
            .piece_around(self.middle - self.reach);
        Self::new(self.middle, self.reach, |at| !outside.contains(at))
    }

    /// The tiles joined to one of them.
    fn piece_around(&self, start: IVec2) -> Self {
        let mut piece = Self::new(self.middle, self.reach, |_| false);
        let mut queue = vec![start];
        while let Some(at) = queue.pop() {
            if !self.contains(at) || piece.contains(at) {
                continue;
            }
            let cell = at - self.middle + self.reach;
            piece.inside[(cell.y * (2 * self.reach + 1) + cell.x) as usize] = true;
            queue.extend([IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y].map(|step| at + step));
        }
        piece
    }
}

/// Stairs from the edge of a floor to the ground below.
struct Flight {
    /// Tile of the high floor in front of the middle of the stairs.
    top: IVec2,
    slope: Slope,
}

impl Flight {
    fn new(top: IVec2, slope: Slope) -> Self {
        Self { top, slope }
    }

    /// Tile some steps down from the top, and some to the side.
    fn tile(&self, down: i32, side: i32) -> IVec2 {
        self.top
            + match self.slope {
                Slope::X => IVec2::new(down, side),
                Slope::Y => IVec2::new(side, down),
            }
    }

    /// The straight piece of the edge closest to the middle of the mountain.
    fn find(shape: &Shape, slope: Slope, middle: IVec2) -> Option<Self> {
        shape
            .tiles()
            .map(|top| Self::new(top, slope))
            .filter(|flight| flight.fits(shape))
            .min_by_key(|flight| match slope {
                Slope::X => (flight.top.y - middle.y).abs(),
                Slope::Y => (flight.top.x - middle.x).abs(),
            })
    }

    fn fits(&self, shape: &Shape) -> bool {
        // One more tile on each side: below, or the mountain would cover the
        // stairs, and above, or its round edge would cut their corners.
        let with_sides = -HALF_STAIRS - 1..=HALF_STAIRS + 1;
        with_sides
            .clone()
            .all(|side| shape.contains(self.tile(0, side)))
            && (1..=i32::from(FLOOR) + 1).all(|down| {
                with_sides
                    .clone()
                    .all(|side| !shape.contains(self.tile(down, side)))
            })
    }

    fn build(&self, map: &mut Map, low: u8) {
        for step in 0..FLOOR {
            for side in -HALF_STAIRS..=HALF_STAIRS {
                let at = self.tile(i32::from(FLOOR - step), side);
                if let Some(tile) = map.tile_mut(at) {
                    tile.set_stairs(self.slope, low + step);
                }
            }
        }
    }
}

/// Takes away the scenery that would close the stairs, or that would look wrong
/// next to a cliff.
fn tidy_scenery(map: &mut Map, site: &Site) {
    let any = |map: &Map, at: IVec2, reach: i32, test: &dyn Fn(IVec2) -> bool| {
        square(reach).any(|offset| map.tile(at + offset).is_some() && test(at + offset))
    };
    for at in square(site.radius as i32 + 2 * TERRACE).map(|offset| site.middle + offset) {
        let Some(tile) = map.tile(at).filter(|tile| tile.prop().is_some()) else {
            continue;
        };
        let height_of = |at: IVec2| map.tile(at).map_or(0, |tile| tile.corners().back);
        let is_stairs = |at: IVec2| map.tile(at).is_some_and(|tile| tile.stairs().is_some());
        let is_higher = |at: IVec2| height_of(at) > tile.height();
        let is_covered = [IVec2::X, IVec2::Y, IVec2::ONE]
            .into_iter()
            .any(|front| is_higher(at + front));
        // Up there everything must stay within reach, so nothing stands close
        // to an edge or to something else.
        let is_crowded = tile.height() > 0
            && square(1).any(|offset| {
                offset != IVec2::ZERO
                    && (height_of(at + offset) != tile.height() || !map.is_walkable(at + offset))
            });
        let is_wrong = any(map, at, 1, &is_stairs)
            || is_covered
            || tile.is_blocked()
                && (any(map, at, 2, &is_stairs) || any(map, at, 2, &is_higher) || is_crowded);
        if is_wrong && let Some(tile) = map.tile_mut(at) {
            tile.set_prop(None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floors_are_smooth_and_have_stairs_on_both_visible_sides() {
        let site = Site {
            middle: IVec2::splat(200),
            radius: 13.0,
            floors: 3,
        };
        let mut found = 0;
        for seed in 0..40 {
            let shape = Shape::blob(&site, 0, seed, &Shape::everywhere(&site));
            for at in shape.tiles() {
                // No tile sticks out alone.
                let around = square(1).filter(|offset| shape.contains(at + *offset));
                assert!(around.count() >= 4, "{at}");
            }
            found += [Slope::X, Slope::Y]
                .into_iter()
                .filter(|slope| Flight::find(&shape, *slope, site.middle).is_some())
                .count();
        }
        assert!(found > 60, "{found} stairs");
    }
}
