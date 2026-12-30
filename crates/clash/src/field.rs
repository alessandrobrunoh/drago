//! The field of the battle: a wide flat stretch of the open world, seen with the
//! Azzurri on the left of the screen and the Rossi on its right.

use bevy::prelude::*;
use drago_rules::{
    battle::Team,
    config::WORLD_SIZE,
    world::{
        grid::{Arena, Map, Prop, Tile, tile_center, tile_of},
        random::Rng,
    },
};

/// Tiles from the middle to the ends: along the way from one army to the other,
/// and along the lines.
pub const DEPTH: f32 = 25.0;
pub const WIDTH: f32 = 23.0;
/// Tiles of the wood around the field of [`clearing`], and between the two.
const WOOD: f32 = 14.0;
const EDGE: f32 = 2.5;
/// The part of the tiles of the wood with something on them.
const THICK: f32 = 0.07;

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

/// A flat world with nothing but the field and a thin wood around it. The size
/// of a map never changes, but it takes a moment to make this one, against the
/// seconds of the whole world. The dragon has to be somewhere: far away.
pub fn clearing() -> (Map, Field) {
    let dragon = Vec2::new(90.0, 90.0);
    let arena = Arena {
        center: dragon,
        radius: 13.0,
        chest: dragon - Vec2::Y * 10.0,
        exits: [dragon - Vec2::X * 13.0, dragon + Vec2::X * 13.0],
    };
    let field = Field {
        center: Vec2::splat(WORLD_SIZE as f32 / 2.0),
    };
    let mut map = Map::open(field.center, arena);
    let mut rng = Rng::new(1);
    let middle = tile_of(field.center);
    let reach = (DEPTH + WIDTH + WOOD) as i32 + 2;
    for y in -reach..=reach {
        for x in -reach..=reach {
            let at = middle + IVec2::new(x, y);
            let (forward, across) = field.read(Team::Blue, tile_center(at));
            let outside = (forward.abs() - DEPTH).max(across.abs() - WIDTH);
            // Asked for every tile, so that one more never moves the others.
            let (chance, prop) = (
                rng.unit(),
                rng.pick(&[Prop::Boulder, Prop::Oak, Prop::Pine, Prop::Birch]),
            );
            if (EDGE..=WOOD).contains(&outside)
                && chance < THICK
                && let Some(tile) = map.tile_mut(at)
            {
                tile.set_prop(Some(prop));
            }
        }
    }
    (map, field)
}

/// Sign of the way forward of a side along [`Field::AXIS`].
pub fn direction(side: Team) -> f32 {
    match side {
        Team::Blue => 1.0,
        Team::Red => -1.0,
    }
}
