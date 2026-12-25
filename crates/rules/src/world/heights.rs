//! High and low ground: where cliffs stop who walks, and where everything
//! appears on the screen once the ground is no longer flat.
//!
//! Rules still work on the flat ground. A height only decides which tiles can
//! be reached from which, and how much higher a position is drawn.

use bevy::prelude::*;

use super::{
    grid::{Map, Slope, Tile, tile_of},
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
    /// Height of the ground at a position, in steps.
    pub fn height(&self, at: Vec2) -> f32 {
        self.tile_at(at)
            .map_or(0.0, |tile| tile.height_at(at - at.floor()))
    }

    /// Whether higher ground stands between a position and who looks.
    pub fn is_covered(&self, at: Vec2) -> bool {
        // Two steps are as tall on the screen as a tile seen from corner to
        // corner.
        self.height(at + 1.0) - self.height(at) >= f32::from(FLOOR) - 0.01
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

    /// Whether there is a jump in height on the straight line between two
    /// points. Blows from close by do not cross it, arrows and magic do.
    pub fn has_cliff(&self, from: Vec2, to: Vec2) -> bool {
        let steps = (from.distance(to) / 0.2).ceil().max(1.0) as i32;
        let mut last = self.height(from);
        (1..=steps).any(|step| {
            let next = self.height(from.lerp(to, step as f32 / steps as f32));
            let jump = (next - last).abs();
            last = next;
            jump > CLIFF
        })
    }

    /// Where a position on the ground is drawn.
    pub fn to_screen(&self, ground: Vec2) -> Vec2 {
        iso::to_screen(ground) + Vec2::new(0.0, self.height(ground) * STEP_HEIGHT)
    }

    /// The position seen at a point of the screen: the nearest to who looks,
    /// when high ground covers the one behind it.
    pub fn to_ground(&self, screen: Vec2) -> Vec2 {
        const PARTS: i32 = 8;
        (1..=i32::from(HIGHEST) * PARTS)
            .rev()
            .map(|part| part as f32 / PARTS as f32)
            .find_map(|height| {
                let ground = iso::to_ground(screen - Vec2::new(0.0, height * STEP_HEIGHT));
                (self.height(ground) >= height).then_some(ground)
            })
            .unwrap_or_else(|| iso::to_ground(screen))
    }

    /// Drawing order of something that stands at this position.
    pub fn depth(&self, ground: Vec2) -> f32 {
        iso::depth(ground) + self.height(ground) * DEPTH_PER_STEP
    }

    /// Drawing order of the ground of a tile when it stands in front of who
    /// walks behind it, at the bottom.
    pub fn depth_of_tile(&self, at: IVec2) -> f32 {
        let height = self.tile(at).map_or(0, Tile::height);
        // A little before its back corner: whoever stands on it comes after.
        iso::depth(at.as_vec2() - 0.2) + f32::from(height) * DEPTH_PER_STEP
    }

    /// Whether the picture of this tile covers lower ground behind it.
    pub fn is_rim(&self, at: IVec2) -> bool {
        let Some(tile) = self.tile(at).filter(|tile| tile.is_uneven()) else {
            return false;
        };
        let height = tile.corners().back;
        [IVec2::NEG_X, IVec2::NEG_Y, IVec2::NEG_ONE]
            .into_iter()
            .filter_map(|offset| self.tile(at + offset))
            .any(|other| other.corners().front < height)
    }

    /// Whether everything around a position is at its same height.
    pub fn is_level(&self, at: Vec2, reach: i32) -> bool {
        let middle = tile_of(at);
        let height = self.tile(middle).map_or(0, Tile::height);
        square(reach).all(|offset| {
            self.tile(middle + offset)
                .is_none_or(|tile| tile.height() == height && tile.stairs().is_none())
        })
    }
}

/// Offsets of the tiles up to a distance, on each axis.
pub(super) fn square(reach: i32) -> impl Iterator<Item = IVec2> {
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
        assert!(!map.has_cliff(Vec2::new(18.5, 11.5), Vec2::new(23.5, 11.5)));
        assert!(map.has_cliff(Vec2::new(18.5, 15.5), Vec2::new(20.5, 15.5)));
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
