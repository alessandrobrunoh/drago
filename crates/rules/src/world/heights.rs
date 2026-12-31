//! High and low ground: where cliffs stop who walks, and where everything
//! appears on the screen once the ground is no longer flat.
//!
//! Rules still work on the flat ground. A height only decides which tiles can
//! be reached from which, and how much higher a position is drawn.

use bevy::prelude::*;

use super::{
    edges::BENDS_PER_FLOOR,
    grid::{Map, Prop, Slope, Tile, tile_center, tile_of},
    iso::{self, STEP_HEIGHT},
};

/// Steps between a floor and the next one. A flight of stairs is as many tiles
/// long, one step for each tile.
pub const FLOOR: u8 = 2;
/// The highest ground, in steps.
pub const HIGHEST: u8 = 3 * FLOOR;
/// A jump in height that nobody can walk: stairs climb much more slowly.
const CLIFF: f32 = 0.6;

/// Added to the depth for each step. It must bring who stands on a floor over
/// its tiles, and the tiles over who walks behind them at the bottom.
const DEPTH_PER_STEP: f32 = 0.06;

/// Heights of the four corners of a tile: back, right, left and front as they
/// appear on the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Corners {
    pub back: u8,
    pub right: u8,
    pub left: u8,
    pub front: u8,
}

impl Tile {
    pub fn corners(self) -> Corners {
        let low = self.height();
        let (right, left) = match self.stairs() {
            None => {
                return Corners {
                    back: low,
                    right: low,
                    left: low,
                    front: low,
                };
            }
            Some(Slope::X) => (low, low + 1),
            Some(Slope::Y) => (low + 1, low),
        };
        Corners {
            back: low + 1,
            right,
            left,
            front: low,
        }
    }

    /// Height at a point, measured from the back corner of the tile.
    pub fn height_at(self, inside: Vec2) -> f32 {
        let low = f32::from(self.height());
        match self.stairs() {
            None => low,
            Some(Slope::X) => low + 1.0 - inside.x,
            Some(Slope::Y) => low + 1.0 - inside.y,
        }
    }
}

impl Map {
    /// Height of the ground at a position, in steps. The edge of a floor is a
    /// curve that goes among the middles of high and low tiles, not a line
    /// along their sides.
    pub fn height(&self, at: Vec2) -> f32 {
        let Some(tile) = self.tile_at(at) else {
            return 0.0;
        };
        if tile.stairs().is_some() {
            return tile.height_at(at - at.floor());
        }
        let middle = tile_of(at);
        if self.is_flat(middle) {
            return tile.height().into();
        }
        f32::from(floor_of(self.floors(middle).at(at - at.floor())) * FLOOR)
    }

    /// Whether all the tiles of a rectangle are at one height, without stairs.
    fn is_same(&self, from: IVec2, to: IVec2, height: u8) -> bool {
        (from.y..=to.y).all(|y| {
            (from.x..=to.x).all(|x| {
                self.tile(IVec2::new(x, y))
                    .is_none_or(|tile| tile.height() == height && tile.stairs().is_none())
            })
        })
    }

    /// Floors under a tile. Stairs count as the floor at their foot.
    pub(super) fn floor(&self, at: IVec2) -> f32 {
        self.tile(at)
            .map_or(0.0, |tile| f32::from(tile.height() / FLOOR))
    }

    /// Floors under a tile, bent by [`Map::round_edges`].
    fn bent(&self, at: IVec2) -> f32 {
        self.floor(at) + f32::from(self.bend(at)) / BENDS_PER_FLOOR
    }

    /// Whether the ground is at a single height in the whole tile and right
    /// around it.
    pub fn is_flat(&self, at: IVec2) -> bool {
        self.tile(at)
            .is_none_or(|tile| self.is_same(at - 1, at + 1, tile.height()))
    }

    /// Whether higher ground stands between a position and who looks.
    pub fn is_covered(&self, at: Vec2) -> bool {
        // Two steps are as tall on the screen as a tile seen from corner to
        // corner.
        let height = self.height(at);
        [0.25, 0.5, 0.75, 1.0].into_iter().any(|near| {
            let rise = self.height(at + near) - height;
            rise >= f32::from(FLOOR) * near - 0.01
        })
    }

    /// Whether the ground goes on without a jump between two tiles that share a
    /// side.
    pub fn is_joined(&self, at: IVec2, next: IVec2) -> bool {
        let (Some(tile), Some(other)) = (self.tile(at), self.tile(next)) else {
            return false;
        };
        if !tile.is_uneven() && !other.is_uneven() {
            return true;
        }
        let (a, b) = (tile.corners(), other.corners());
        match (next - at).into() {
            (1, 0) => (a.right, a.front) == (b.back, b.left),
            (-1, 0) => (a.back, a.left) == (b.right, b.front),
            (0, 1) => (a.left, a.front) == (b.back, b.right),
            (0, -1) => (a.back, a.right) == (b.left, b.front),
            _ => false,
        }
    }

    /// Whether there is a wall or a jump in height on the straight line between
    /// two points. Blows from close by do not cross it, arrows and magic do.
    pub fn has_barrier(&self, from: Vec2, to: Vec2) -> bool {
        let steps = (from.distance(to) / 0.2).ceil().max(1.0) as i32;
        let mut last = self.height(from);
        (1..=steps).any(|step| {
            let at = from.lerp(to, step as f32 / steps as f32);
            let next = self.height(at);
            let jump = (next - last).abs();
            last = next;
            jump > CLIFF || self.tile_at(at).is_some_and(Tile::is_wall)
        })
    }

    /// Whether something between two points protects from a wave: a wall, a cliff
    /// or furniture taller than a person. What stands on the tiles of the two
    /// points themselves does not count.
    pub fn is_sheltered(&self, from: Vec2, to: Vec2) -> bool {
        if self.has_barrier(from, to) {
            return true;
        }
        let ends = [tile_of(from), tile_of(to)];
        let steps = (from.distance(to) / 0.1).ceil().max(1.0) as i32;
        (1..steps)
            .map(|step| tile_of(from.lerp(to, step as f32 / steps as f32)))
            .filter(|at| !ends.contains(at))
            .any(|at| {
                let prop = self.tile(at).and_then(Tile::prop);
                prop.is_some_and(Prop::is_tall)
            })
    }

    /// Whether a character as wide as twice `reach` stands on one piece of
    /// ground: a floor, or the slope of the stairs.
    pub fn is_whole(&self, at: Vec2, reach: f32) -> bool {
        let tile = tile_of(at);
        if self.is_flat(tile) {
            return true;
        }
        let [a, b, c, d] = [
            Vec2::new(-1.0, -1.0),
            Vec2::new(1.0, -1.0),
            Vec2::new(-1.0, 1.0),
            Vec2::new(1.0, 1.0),
        ]
        .map(|corner| self.height(at + corner * reach));
        // Beside the stairs the corners are not on the same plane.
        let is_plane = (a + d - b - c).abs() < 0.1;
        let slope = a.max(b).max(c).max(d) - a.min(b).min(c).min(d);
        is_plane && slope < CLIFF
    }

    /// Where a position on the ground is drawn.
    pub fn to_screen(&self, ground: Vec2) -> Vec2 {
        iso::to_screen(ground) + Vec2::new(0.0, self.height(ground) * STEP_HEIGHT)
    }

    /// The position seen at a point of the screen: the nearest to who looks,
    /// when high ground covers the one behind it.
    pub fn to_ground(&self, screen: Vec2) -> Vec2 {
        self.seen(|height| iso::to_ground(screen - Vec2::new(0.0, height * STEP_HEIGHT)))
    }

    /// The position met first by who looks along a line, given where the line
    /// is at each height.
    pub fn seen(&self, line: impl Fn(f32) -> Vec2) -> Vec2 {
        const PARTS: i32 = 8;
        (1..=i32::from(HIGHEST) * PARTS)
            .rev()
            .map(|part| part as f32 / PARTS as f32)
            .find_map(|height| {
                let ground = line(height);
                (self.height(ground) >= height).then_some(ground)
            })
            .unwrap_or_else(|| line(0.0))
    }

    /// Drawing order of something that stands at this position.
    pub fn depth(&self, ground: Vec2) -> f32 {
        iso::depth(ground) + self.height(ground) * DEPTH_PER_STEP
    }

    /// Drawing order of the ground of a tile when it stands in front of who
    /// walks behind it, at the bottom.
    pub fn depth_of_tile(&self, at: IVec2) -> f32 {
        let height = match self.tile(at) {
            Some(tile) if tile.stairs().is_some() || self.is_flat(at) => tile.height().into(),
            _ => inside(at).map(|spot| self.height(spot)).fold(0.0, f32::max),
        };
        // A little before its back corner: whoever stands on it comes after.
        iso::depth(at.as_vec2() - 0.2) + height * DEPTH_PER_STEP
    }

    /// Whether the picture of this tile covers lower ground behind it.
    pub fn is_rim(&self, at: IVec2) -> bool {
        !self.is_flat(at)
            && inside(at).any(|spot| {
                let height = self.height(spot);
                [0.25, 0.5, 1.0]
                    .into_iter()
                    .any(|far| self.height(spot - far) < height - CLIFF)
            })
    }

    /// Whether everything around a position is at its same height.
    pub fn is_level(&self, at: Vec2, reach: i32) -> bool {
        let middle = tile_of(at);
        let height = self.tile(middle).map_or(0, Tile::height);
        self.is_same(middle - reach, middle + reach, height)
    }
}

/// A quantity known for a tile and its eight neighbors, that changes from one to
/// the other without corners. Points are measured from the back corner of the
/// tile.
#[derive(Clone, Copy, Debug, Default)]
pub struct Blend(pub [[f32; 3]; 3]);

impl Blend {
    /// How much each neighbor counts along one side of the tile.
    fn parts(at: f32) -> [f32; 3] {
        let (left, right) = ((1.0 - at).powi(2) / 2.0, at.powi(2) / 2.0);
        [left, 1.0 - left - right, right]
    }

    /// How fast [`Blend::parts`] change.
    fn changes(at: f32) -> [f32; 3] {
        [at - 1.0, 1.0 - 2.0 * at, at]
    }

    fn sum(&self, across: [f32; 3], down: [f32; 3]) -> f32 {
        let row = |row: &[f32; 3]| -> f32 { row.iter().zip(across).map(|(a, b)| a * b).sum() };
        self.0.iter().zip(down).map(|(a, b)| row(a) * b).sum()
    }

    pub fn at(&self, inside: Vec2) -> f32 {
        self.sum(Self::parts(inside.x), Self::parts(inside.y))
    }

    /// Direction in which it grows, longer where it grows faster.
    pub fn slope(&self, inside: Vec2) -> Vec2 {
        Vec2::new(
            self.sum(Self::changes(inside.x), Self::parts(inside.y)),
            self.sum(Self::parts(inside.x), Self::changes(inside.y)),
        )
    }
}

impl Map {
    /// The floors on a tile and right around it, to ask for many points at once.
    pub fn floors(&self, at: IVec2) -> Blend {
        Blend([0, 1, 2].map(|y| [0, 1, 2].map(|x| self.bent(at + IVec2::new(x, y) - 1))))
    }
}

/// Floor at a point, given what [`Map::floors`] tells there.
pub fn floor_of(blend: f32) -> u8 {
    (blend - 0.5).ceil().max(0.0) as u8
}

/// Points spread over a tile.
fn inside(at: IVec2) -> impl Iterator<Item = Vec2> {
    square(2).map(move |spot| tile_center(at) + spot.as_vec2() * 0.24)
}

/// Offsets of the tiles up to a distance, on each axis.
pub(crate) fn square(reach: i32) -> impl Iterator<Item = IVec2> {
    (-reach..=reach).flat_map(move |y| (-reach..=reach).map(move |x| IVec2::new(x, y)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::grid::{Arena, tile_center};

    /// A floor that ends at x = 20, with stairs between y = 10 and y = 13.
    fn terrace() -> Map {
        let arena = Arena {
            center: Vec2::splat(300.5),
            radius: 14.0,
            chest: Vec2::splat(310.5),
            exits: [Vec2::splat(285.5); 2],
        };
        let mut map = Map::open(Vec2::splat(5.5), arena);
        for y in 5..20 {
            for x in 5..20 {
                map.tile_mut(IVec2::new(x, y)).unwrap().set_height(FLOOR);
            }
        }
        for y in 10..13 {
            for step in 0..i32::from(FLOOR) {
                let at = IVec2::new(20 + step, y);
                map.tile_mut(at)
                    .unwrap()
                    .set_stairs(Slope::X, FLOOR - 1 - step as u8);
            }
        }
        map.round_edges();
        map
    }

    #[test]
    fn stairs_join_two_floors_and_cliffs_do_not() {
        let map = terrace();
        for x in 18..23 {
            let at = IVec2::new(x, 11);
            assert!(map.is_joined(at, at + IVec2::X), "{at}");
            assert!(map.is_joined(at + IVec2::X, at), "{at}");
        }
        let edge = IVec2::new(19, 15);
        assert!(!map.is_joined(edge, edge + IVec2::X));
        assert!(!map.is_joined(edge + IVec2::X, edge));
        // Nobody climbs from the side.
        let side = IVec2::new(20, 12);
        assert!(!map.is_joined(side, side + IVec2::Y));
        assert!(map.is_joined(side, side - IVec2::Y));
    }

    #[test]
    fn heights_change_smoothly_only_on_the_stairs() {
        let map = terrace();
        assert_eq!(map.height(Vec2::new(19.5, 11.5)), 2.0);
        assert_eq!(map.height(Vec2::new(20.5, 11.5)), 1.5);
        assert_eq!(map.height(Vec2::new(21.5, 11.5)), 0.5);
        assert_eq!(map.height(Vec2::new(22.5, 11.5)), 0.0);
        assert!(!map.has_barrier(Vec2::new(18.5, 11.5), Vec2::new(23.5, 11.5)));
        assert!(map.has_barrier(Vec2::new(18.5, 15.5), Vec2::new(20.5, 15.5)));
    }

    #[test]
    fn the_edge_is_round_and_keeps_the_middle_of_each_tile() {
        let map = terrace();
        for y in 3..24 {
            for x in 3..24 {
                let at = IVec2::new(x, y);
                let tile = map.tile(at).unwrap();
                if tile.stairs().is_none() {
                    let height = map.height(tile_center(at));
                    assert_eq!(height, f32::from(tile.height()), "{at}");
                    assert!(map.is_whole(tile_center(at), 0.24), "{at}");
                }
            }
        }
        // Straight along the sides, but the corners are cut.
        assert_eq!(map.height(Vec2::new(5.05, 8.5)), 2.0);
        assert_eq!(map.height(Vec2::new(4.95, 8.5)), 0.0);
        assert_eq!(map.height(Vec2::new(5.05, 5.05)), 0.0);
        assert_eq!(map.height(Vec2::new(19.95, 19.95)), 0.0);
        // Nobody walks over the edge, nor off the side of the stairs.
        assert!(!map.is_whole(Vec2::new(5.1, 8.5), 0.24));
        assert!(!map.is_whole(Vec2::new(20.5, 13.0), 0.24));
        assert!(map.is_whole(Vec2::new(20.5, 11.5), 0.24));
        assert!(map.is_whole(Vec2::new(20.0, 11.5), 0.24));
    }

    #[test]
    fn close_blows_do_not_cross_a_wall() {
        let mut map = terrace();
        let wall = IVec2::new(30, 30);
        map.tile_mut(wall).unwrap().build_wall();
        let middle = tile_center(wall);
        assert!(map.has_barrier(middle - Vec2::X, middle + Vec2::X));
        assert!(!map.has_barrier(middle + Vec2::X, middle + Vec2::X * 2.0));
    }

    #[test]
    fn the_mouse_finds_what_it_points_at() {
        let map = terrace();
        for at in [
            Vec2::new(18.3, 17.2),
            Vec2::new(20.5, 11.5),
            Vec2::new(21.4, 10.6),
            Vec2::new(25.5, 11.5),
            Vec2::new(2.5, 2.5),
        ] {
            let found = map.to_ground(map.to_screen(at));
            assert!(found.distance(at) < 0.1, "{at} {found}");
        }
        // Right behind the edge the floor covers the ground.
        let hidden = Vec2::new(4.5, 10.5);
        let found = map.to_ground(map.to_screen(hidden));
        assert_eq!(map.height(found), 2.0);
        assert!(map.is_covered(hidden) && !map.is_covered(found));
    }

    #[test]
    fn a_floor_covers_who_is_behind_and_not_who_stands_on_it() {
        let map = terrace();
        let behind = map.depth(Vec2::new(4.76, 10.9));
        let rim = IVec2::new(5, 10);
        assert!(map.is_rim(rim));
        assert!(!map.is_rim(rim + IVec2::ONE * 3));
        assert!(behind < map.depth_of_tile(rim));
        for y in [10.05, 10.95] {
            assert!(map.depth(Vec2::new(5.24, y)) > map.depth_of_tile(rim));
        }
        // Whoever is under the front edge covers it.
        let front = IVec2::new(19, 15);
        assert!(map.depth(tile_center(front + IVec2::X)) > map.depth_of_tile(front));
    }
}
