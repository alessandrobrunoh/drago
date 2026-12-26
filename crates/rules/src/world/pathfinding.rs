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
pub(super) const CLEARANCE: f32 = 0.24;
/// Distance between two positions checked on a line.
const STEP: f32 = 0.15;

/// Degrees that a straight walk can turn to follow a wall. Beyond these the
/// wall is in front, and the walk ends there.
const SLIDES: [f32; 6] = [15.0, -15.0, 30.0, -30.0, 45.0, -45.0];
/// Steps to the side that get past one tile, but not past a wall.
const SIDESTEPS: [f32; 6] = [0.25, -0.25, 0.5, -0.5, 0.8, -0.8];
/// Length of a tile, with the room of a character before and after it.
const PAST_A_TILE: f32 = 1.6;
/// Points of a straight walk before it is given up.
const MOST_POINTS: usize = 400;
/// Tiles joined in a single line when a straight walk is made smooth. Longer
/// lines would cost more than they are worth.
const SMOOTHING: f32 = 2.0;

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
    straighten(map, from, &points, f32::INFINITY)
}

/// Points to walk through without looking for a way: straight ahead, up to what
/// is in the middle. Finding the way around a wall or down a hill is up to who
/// plays. A wall touched sideways is followed for as long as it leads on, and
/// something as small as a tree is stepped around.
pub fn walk_straight(map: &Map, from: Vec2, to: Vec2) -> Vec<Vec2> {
    let to = from + (to - from).clamp_length_max(PATH_RADIUS as f32 - 1.0);
    if is_line_clear(map, from, to) {
        return vec![to];
    }
    // Pushed against something: first back to where there is room.
    if !has_room(map, from) {
        return find_path(map, from, to).into_iter().take(1).collect();
    }
    let mut points = Vec::new();
    let mut at = from;
    while at.distance(to) > 0.01 && points.len() < MOST_POINTS {
        if let Some(next) = step_ahead(map, at, to) {
            points.push(next);
            at = next;
        } else if let Some([beside, past]) = step_around(map, at, to) {
            points.extend([beside, past]);
            at = past;
        } else {
            break;
        }
    }
    straighten(map, from, &points, SMOOTHING)
}

/// The next position towards a point, turning a little if something is there.
fn step_ahead(map: &Map, at: Vec2, to: Vec2) -> Option<Vec2> {
    let step = (to - at).clamp_length_max(STEP);
    // The shorter step ends right against the obstacle.
    [step, step * 0.3]
        .into_iter()
        .chain(SLIDES.map(|angle| Vec2::from_angle(angle.to_radians()).rotate(step)))
        .map(|step| at + step)
        .find(|next| next.distance(to) < at.distance(to) && has_room(map, *next))
}

/// Two positions, beside a small obstacle and past it, if the way is free.
fn step_around(map: &Map, at: Vec2, to: Vec2) -> Option<[Vec2; 2]> {
    let ahead = (to - at).clamp_length_max(PAST_A_TILE);
    let side = ahead.normalize_or_zero().perp();
    SIDESTEPS
        .map(|width| at + side * width)
        .into_iter()
        .map(|beside| [beside, beside + ahead])
        .find(|[beside, past]| {
            past.distance(to) < at.distance(to)
                && is_line_clear(map, at, *beside)
                && is_line_clear(map, *beside, *past)
        })
}

/// Whether the tiles under a character are free, and no cliff runs among them.
fn has_room(map: &Map, at: Vec2) -> bool {
    let from = tile_of(at - CLEARANCE);
    let to = tile_of(at + CLEARANCE);
    [from, IVec2::new(to.x, from.y), IVec2::new(from.x, to.y), to]
        .into_iter()
        .all(|tile| map.is_walkable(tile))
        && map.is_whole(at, CLEARANCE)
}

/// Whether a character can step from a tile to one of its eight neighbors.
pub fn can_step(map: &Map, at: IVec2, next: IVec2) -> bool {
    let step = next - at;
    let goes = |from: IVec2, to: IVec2| map.is_walkable(to) && map.is_joined(from, to);
    if step.x == 0 || step.y == 0 {
        return goes(at, next);
    }
    // Diagonal steps need both sides free, or characters would cut corners.
    let sides = [IVec2::new(step.x, 0), IVec2::new(0, step.y)];
    sides
        .into_iter()
        .all(|side| goes(at, at + side) && goes(at + side, next))
}

/// Whether a character can walk straight between two points.
pub fn is_line_clear(map: &Map, from: Vec2, to: Vec2) -> bool {
    let steps = (from.distance(to) / STEP).ceil().max(1.0) as i32;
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
            let diagonal = step.x != 0 && step.y != 0;
            let next_cost = cost + if diagonal { DIAGONAL } else { STRAIGHT };
            if next_cost < costs[index] && can_step(map, current, next) {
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

/// Drops the points that a straight line can skip, if it is not `longest`.
fn straighten(map: &Map, from: Vec2, points: &[Vec2], longest: f32) -> Vec<Vec2> {
    let mut path = Vec::new();
    let mut current = from;
    let mut next = 0;
    while next < points.len() {
        let mut far = next;
        while let Some(&point) = points.get(far + 1)
            && current.distance(point) <= longest
            && is_line_clear(map, current, point)
        {
            far += 1;
        }
        current = points[far];
        path.push(current);
        next = far + 1;
    }
    path
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::grid::Arena;

    const FROM: Vec2 = Vec2::new(50.5, 50.5);

    /// Open ground with these tiles taken, from the first to the last row.
    fn with_wall(x: i32, rows: std::ops::RangeInclusive<i32>) -> Map {
        let arena = Arena {
            center: Vec2::splat(300.5),
            radius: 14.0,
            chest: Vec2::splat(310.5),
            exits: [Vec2::splat(285.5); 2],
        };
        let mut map = Map::open(FROM, arena);
        for y in rows {
            map.tile_mut(IVec2::new(x, y)).unwrap().block();
        }
        map
    }

    /// Where a straight walk ends, after checking that it crosses nothing.
    fn end(map: &Map, to: Vec2) -> Vec2 {
        walk_straight(map, FROM, to).into_iter().fold(FROM, |a, b| {
            assert!(is_line_clear(map, a, b), "{a} {b}");
            b
        })
    }

    #[test]
    fn a_wall_in_front_ends_the_walk() {
        for rows in [40..=60, 49..=52] {
            let map = with_wall(55, rows);
            let to = Vec2::new(58.5, 50.5);
            let end = end(&map, to);
            assert!((54.6..54.8).contains(&end.x), "{end}");
            assert!((end.y - FROM.y).abs() < 0.2, "{end}");
            // Who has nobody to choose the way still finds it.
            assert_eq!(find_path(&map, FROM, to).last(), Some(&to));
        }
    }

    #[test]
    fn a_single_tree_is_stepped_around() {
        let map = with_wall(55, 50..=50);
        for y in [49.5, 50.2, 50.5, 50.9, 52.5] {
            let to = Vec2::new(58.5, y);
            assert!(end(&map, to).distance(to) < 0.02, "{to}");
        }
    }

    #[test]
    fn a_tree_can_be_the_goal() {
        let map = with_wall(55, 50..=50);
        let tree = Vec2::new(55.5, 50.5);
        assert!(end(&map, tree).distance(tree) < 1.2);
    }

    #[test]
    fn a_wall_touched_sideways_is_followed() {
        let map = with_wall(52, 40..=80);
        let end = end(&map, Vec2::new(54.5, 60.5));
        assert!(end.x < 52.0, "{end}");
        assert!((56.0..60.5).contains(&end.y), "{end}");
    }

    #[test]
    fn who_is_against_something_can_walk_away() {
        let map = with_wall(55, 40..=60);
        let stuck = Vec2::new(54.95, 50.5);
        assert!(!has_room(&map, stuck));
        assert!(!walk_straight(&map, stuck, FROM).is_empty());
    }
}
