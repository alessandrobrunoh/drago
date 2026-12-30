//! The field of the battle: a wide flat stretch of the open world, seen with the
//! Azzurri on the left of the screen and the Rossi on its right.

use bevy::prelude::*;
use drago_client::{
    battle::Team,
    config::WORLD_SIZE,
    world::grid::{Map, Tile, tile_center, tile_of},
};

/// Tiles from the middle to the ends: along the way from one army to the other,
/// and along the lines.
pub const DEPTH: f32 = 25.0;
pub const WIDTH: f32 = 23.0;

#[derive(Resource, Clone, Copy, Debug)]
pub struct Field {
    pub center: Vec2,
}

impl Field {
    /// From the Azzurri towards the Rossi: to the right of the screen.
    pub const AXIS: Vec2 = Vec2::new(
        std::f32::consts::FRAC_1_SQRT_2,
        -std::f32::consts::FRAC_1_SQRT_2,
    );
    /// Along the lines: down the screen.
    pub const LINE: Vec2 = Vec2::new(
        std::f32::consts::FRAC_1_SQRT_2,
        std::f32::consts::FRAC_1_SQRT_2,
    );

    /// Point at `forward` tiles towards the enemy of this side, from the middle,
    /// and `across` tiles along the line.
    pub fn at(&self, side: Team, forward: f32, across: f32) -> Vec2 {
        let forward = forward.clamp(-DEPTH, DEPTH) * direction(side);
        self.center + Self::AXIS * forward + Self::LINE * across.clamp(-WIDTH, WIDTH)
    }

    /// The inverse of [`Self::at`].
    pub fn read(&self, side: Team, point: Vec2) -> (f32, f32) {
        let offset = point - self.center;
        (
            offset.dot(Self::AXIS) * direction(side),
            offset.dot(Self::LINE),
        )
    }

    /// Kept inside the field.
    pub fn hold(&self, point: Vec2) -> Vec2 {
        let (forward, across) = self.read(Team::Blue, point);
        self.at(Team::Blue, forward, across)
    }

    fn tiles(&self) -> impl Iterator<Item = IVec2> {
        let reach = (DEPTH + WIDTH) as i32;
        let middle = tile_of(self.center);
        let field = *self;
        (-reach..=reach)
            .flat_map(move |y| (-reach..=reach).map(move |x| middle + IVec2::new(x, y)))
            .filter(move |at| {
                let (forward, across) = field.read(Team::Blue, tile_center(*at));
                forward.abs() <= DEPTH + 1.0 && across.abs() <= WIDTH + 1.0
            })
    }

    /// The flat place with the fewest trees and rocks, outside the city and away
    /// from the arena and the territory. What still stands on it is removed, so
    /// that nobody gets stuck behind a tree.
    pub fn prepare(map: &mut Map) -> Self {
        let plot = map.plot.map(|plot| plot.center);
        let margin = DEPTH + WIDTH;
        let mut best: Option<(usize, Self)> = None;
        let steps = ((WORLD_SIZE as f32 - 2.0 * margin) / 7.0) as i32;
        for y in 0..=steps {
            for x in 0..=steps {
                let center = Vec2::new(x as f32, y as f32) * 7.0 + margin;
                let field = Self { center };
                if center.distance(map.arena.center) < map.arena.radius + margin
                    || plot.is_some_and(|plot| center.distance(plot) < margin + 20.0)
                    || map.city.is_some() && center.distance(map.start) < margin + 30.0
                {
                    continue;
                }
                let fewest = best.map_or(usize::MAX, |(found, _)| found);
                if let Some(blocked) = field.obstacles(map, fewest) {
                    best = Some((blocked, field));
                }
            }
        }
        let (_, field) = best.expect("the world has a flat place");
        for at in field.tiles() {
            if let Some(tile) = map.tile_mut(at)
                && tile.is_blocked()
            {
                tile.set_prop(None);
            }
        }
        field
    }

    /// Trees and rocks on the field, or `None` if the ground is not flat or there
    /// are at least `limit`.
    fn obstacles(&self, map: &Map, limit: usize) -> Option<usize> {
        let mut blocked = 0;
        for at in self.tiles() {
            let tile = map.tile(at)?;
            let is_flat = !tile.is_void()
                && !Tile::is_wall(tile)
                && tile.height() == 0
                && tile.stairs().is_none()
                && !map.is_safe(tile_center(at));
            if !is_flat {
                return None;
            }
            blocked += usize::from(tile.is_blocked());
            if blocked >= limit {
                return None;
            }
        }
        Some(blocked)
    }
}

/// Sign of the way forward of a side along [`Field::AXIS`].
pub fn direction(side: Team) -> f32 {
    match side {
        Team::Blue => 1.0,
        Team::Red => -1.0,
    }
}
