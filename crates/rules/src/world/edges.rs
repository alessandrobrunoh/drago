//! Round edges for the floors, which are made of square tiles.
//!
//! Each tile near an edge counts as a little higher or lower than it is, like
//! the tiles around it: again and again, as when a drop of water loses its
//! corners. The edge is where the floors pass from one half to the other, so it
//! never goes far from where it was. See [`Map::floors`].

use bevy::{platform::collections::HashSet, prelude::*};

use super::{
    grid::{Ground, Map},
    heights::{floor_of, square},
    pathfinding::CLEARANCE,
    random::noise,
};
use crate::config::MAP_SIZE;

/// How many tiles away an edge is felt, and how many times.
const REACH: i32 = 4;
const TIMES: usize = 16;
/// Floors that a tile can go up or down. With one half the edge could touch its
/// middle.
const MOST: f32 = 0.35;
/// How finely tiles go up and down.
pub(super) const BENDS_PER_FLOOR: f32 = 350.0;

/// Tiles between a hollow and a bulge of the rock, and how deep they are.
const WAVES: f32 = 2.7;
const WAVE_HEIGHT: f32 = 0.3;

const SIDE: i32 = MAP_SIZE as i32;

impl Map {
    /// Turns the edges of the floors into wide curves. To be called again
    /// whenever heights change.
    pub fn round_edges(&mut self) {
        self.clear_bends();
        let tiles = self.near_edges();
        let floors = self.melt(&tiles);
        for (at, floors) in tiles.iter().zip(floors) {
            let mut bend = floors - self.floor(*at);
            if self.is_rock(*at) {
                // Never as regular as masonry.
                let wave = noise(0x0E_D6E5, at.x as f32 / WAVES, at.y as f32 / WAVES);
                bend = (bend + (wave * 2.0 - 1.0) * WAVE_HEIGHT).clamp(-MOST, MOST);
            }
            self.set_bend(*at, (bend * BENDS_PER_FLOOR).round() as i8);
        }
        self.keep_middles(tiles);
    }

    /// Tiles whose floors bend. Next to the stairs the edge stays straight, and
    /// the void has no edges.
    fn near_edges(&self) -> Vec<IVec2> {
        let mut is_near = vec![false; MAP_SIZE * MAP_SIZE];
        // Those on the border of the map have no neighbors to look at.
        let all = || (1..SIDE - 1).flat_map(|y| (1..SIDE - 1).map(move |x| IVec2::new(x, y)));
        for at in all() {
            let floor = self.floor(at);
            if self.floor(at + IVec2::X) != floor || self.floor(at + IVec2::Y) != floor {
                let border = IVec2::splat(SIDE - 1);
                for near in square(REACH).map(|offset| (at + offset).clamp(IVec2::ZERO, border)) {
                    is_near[index(near)] = true;
                }
            }
        }
        let can_bend = |at: &IVec2| {
            is_near[index(*at)]
                && square(1).all(|offset| {
                    let tile = self.tile(at + offset);
                    tile.is_some_and(|tile| tile.stairs().is_none() && !tile.is_void())
                })
        };
        all().filter(can_bend).collect()
    }

    /// Floors under some tiles, after a while that each one takes after the
    /// tiles around it.
    fn melt(&self, tiles: &[IVec2]) -> Vec<f32> {
        let all = (0..SIDE).flat_map(|y| (0..SIDE).map(move |x| IVec2::new(x, y)));
        let mut floors: Vec<f32> = all.map(|at| self.floor(at)).collect();
        let bent = |at: &IVec2, floors: &[f32]| {
            let row = |at: usize| floors[at - 1] + 2.0 * floors[at] + floors[at + 1];
            let here = index(*at);
            let sum = row(here - MAP_SIZE) + 2.0 * row(here) + row(here + MAP_SIZE);
            let own = self.floor(*at);
            (sum / 16.0).clamp(own - MOST, own + MOST)
        };
        let mut next = Vec::new();
        for _ in 0..TIMES {
            next = tiles.iter().map(|at| bent(at, &floors)).collect();
            for (at, bent) in tiles.iter().zip(&next) {
                floors[index(*at)] = *bent;
            }
        }
        next
    }

    fn is_rock(&self, at: IVec2) -> bool {
        square(2).all(|offset| {
            let tile = self.tile(at + offset);
            tile.is_none_or(|tile| tile.ground() == Ground::Wild)
        })
    }

    /// Makes the edge straighter where it takes away the middle of a tile:
    /// paths go from one to the other.
    fn keep_middles(&mut self, mut tiles: Vec<IVec2>) {
        let around = |tiles: Vec<IVec2>| -> Vec<IVec2> {
            let near = |at: IVec2| square(1).map(move |offset| at + offset);
            let tiles: HashSet<IVec2> = tiles.into_iter().flat_map(near).collect();
            tiles.into_iter().collect()
        };
        while !tiles.is_empty() {
            tiles.retain(|at| self.is_cut(*at));
            let mut bent = around(tiles);
            bent.retain(|at| self.bend(*at) != 0);
            for at in &bent {
                self.set_bend(*at, self.bend(*at) / 2);
            }
            tiles = around(bent);
        }
    }

    fn is_cut(&self, at: IVec2) -> bool {
        let floors = self.floors(at);
        let ways = [-CLEARANCE, CLEARANCE];
        let mut corners = ways
            .into_iter()
            .flat_map(|x| ways.map(|y| Vec2::new(x, y) + 0.5));
        corners.any(|corner| f32::from(floor_of(floors.at(corner))) != self.floor(at))
    }
}

fn index(at: IVec2) -> usize {
    (at.y * SIDE + at.x) as usize
}
