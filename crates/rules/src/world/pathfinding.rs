//! Finds a way around obstacles: A* on the tiles near the start, then
//! straightened so that characters do not move tile by tile.

use std::{cmp::Reverse, collections::BinaryHeap};

use bevy::prelude::*;

use super::grid::{Map, tile_center, tile_of};
use crate::config::PATH_RADIUS;

const SIDE: usize = (PATH_RADIUS * 2 + 1) as usize;
const STRAIGHT: u32 = 10;
const DIAGONAL: u32 = 14;
/// Room a walking character needs around its center.
const CLEARANCE: f32 = 0.24;

const NEIGHBORS: [IVec2; 8] = [
    IVec2::new(1, 0),
    IVec2::new(-1, 0),
    IVec2::new(0, 1),
    IVec2::new(0, -1),
    IVec2::new(1, 1),
    IVec2::new(1, -1),
    IVec2::new(-1, 1),
    IVec2::new(-1, -1),
];

/// Points to walk through, start excluded. When the goal cannot be reached the
/// path ends at the closest reachable point; it is empty if there is none.
pub fn find_path(map: &Map, from: Vec2, to: Vec2) -> Vec<Vec2> {
    let to = from + (to - from).clamp_length_max(PATH_RADIUS as f32 - 1.0);
    if is_line_clear(map, from, to) {
        return vec![to];
    }
    let start = tile_of(from);
    let goal = tile_of(to);
    let Some(tiles) = search(map, start, goal) else {
        return Vec::new();
    };
    let mut points: Vec<Vec2> = tiles.iter().map(|tile| tile_center(*tile)).collect();
    if tiles.last() == Some(&goal) && has_room(map, to) {
        points.pop();
        points.push(to);
    }
    straighten(map, from, &points)
}

fn has_room(map: &Map, at: Vec2) -> bool {
    [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)]
        .into_iter()
        .all(|(x, y)| map.is_walkable(tile_of(at + Vec2::new(x, y) * CLEARANCE)))
}

/// Whether a character can walk straight between two points.
pub fn is_line_clear(map: &Map, from: Vec2, to: Vec2) -> bool {
    let steps = (from.distance(to) / 0.15).ceil().max(1.0) as i32;
    (1..=steps).all(|step| has_room(map, from.lerp(to, step as f32 / steps as f32)))
}

fn distance(a: IVec2, b: IVec2) -> u32 {
    let gap = (a - b).abs();
    let (long, short) = (gap.max_element() as u32, gap.min_element() as u32);
    STRAIGHT * (long - short) + DIAGONAL * short
}

fn search(map: &Map, start: IVec2, goal: IVec2) -> Option<Vec<IVec2>> {
    let corner = start - IVec2::splat(PATH_RADIUS);
    let slot = |tile: IVec2| {
        let local = tile - corner;
        let range = 0..SIDE as i32;
        (range.contains(&local.x) && range.contains(&local.y))
            .then(|| local.y as usize * SIDE + local.x as usize)
    };
    let mut costs = vec![u32::MAX; SIDE * SIDE];
    let mut previous = vec![IVec2::MIN; SIDE * SIDE];
    let mut open = BinaryHeap::new();
    costs[slot(start)?] = 0;
    open.push(Reverse((distance(start, goal), 0, start.x, start.y)));
    let mut best = (distance(start, goal), start);

    while let Some(Reverse((_, cost, x, y))) = open.pop() {
        let current = IVec2::new(x, y);
        if cost > costs[slot(current)?] {
            continue;
        }
        let left = distance(current, goal);
        if left < best.0 {
            best = (left, current);
        }
        if current == goal {
            break;
        }
        for step in NEIGHBORS {
            let next = current + step;
            let Some(index) = slot(next) else { continue };
            // Diagonal steps need both sides free, or characters would cut corners.
            let free = map.is_walkable(next)
                && map.is_walkable(current + IVec2::new(step.x, 0))
                && map.is_walkable(current + IVec2::new(0, step.y));
            let diagonal = step.x != 0 && step.y != 0;
            let next_cost = cost + if diagonal { DIAGONAL } else { STRAIGHT };
            if free && next_cost < costs[index] {
                costs[index] = next_cost;
                previous[index] = current;
                open.push(Reverse((
                    next_cost + distance(next, goal),
                    next_cost,
                    next.x,
                    next.y,
                )));
            }
        }
    }

    let mut tiles = Vec::new();
    let mut current = best.1;
    while current != start {
        tiles.push(current);
        current = previous[slot(current)?];
    }
    tiles.reverse();
    (!tiles.is_empty()).then_some(tiles)
}

/// Drops the points that a straight walk can skip.
fn straighten(map: &Map, from: Vec2, points: &[Vec2]) -> Vec<Vec2> {
    let mut path = Vec::new();
    let mut current = from;
    let mut next = 0;
    while next < points.len() {
        let mut far = next;
        while far + 1 < points.len() && is_line_clear(map, current, points[far + 1]) {
            far += 1;
        }
        current = points[far];
        path.push(current);
        next = far + 1;
    }
    path
}
