//! Conversions between the flat ground, where all rules are computed, and the
//! isometric view, where one ground tile is a diamond of 48x24 pixels.
//!
//! They know nothing of high ground: positions go through [`super::grid::Map`],
//! which has functions with the same names. Directions and sizes use these.

use bevy::prelude::*;

pub const TILE_WIDTH: f32 = 48.0;
pub const TILE_HEIGHT: f32 = 24.0;
/// Pixels between two heights of the ground. See [`super::heights`].
pub const STEP_HEIGHT: f32 = 12.0;

/// Drawing layers, from back to front. Actors and scenery use [`depth`].
pub const LAYER_GROUND: f32 = -20.0;
pub const LAYER_GROUND_SIGNAL: f32 = -10.0;
pub const LAYER_SHADOW: f32 = -5.0;
pub const LAYER_EFFECT: f32 = 230.0;
pub const LAYER_LABEL: f32 = 300.0;

/// Ground position to Bevy world position, whose Y axis points up.
pub fn to_screen(ground: Vec2) -> Vec2 {
    Vec2::new(
        (ground.x - ground.y) * TILE_WIDTH / 2.0,
        -(ground.x + ground.y) * TILE_HEIGHT / 2.0,
    )
}

/// Inverse of [`to_screen`].
pub fn to_ground(screen: Vec2) -> Vec2 {
    let across = screen.x / (TILE_WIDTH / 2.0);
    let down = -screen.y / (TILE_HEIGHT / 2.0);
    Vec2::new((down + across) / 2.0, (down - across) / 2.0)
}

/// How fast a walk up or down the screen looks, next to one from side to side.
/// The view squeezes the ground to a half, so without [`haste`] it would be 0.5
/// and every direction would feel different. With 1.0 they would look the same,
/// but who runs up or down would leave every area in half of the time.
const UPRIGHT: f32 = 0.8;

/// Tiles walked in this direction in the time of one along a side of a tile.
pub fn haste(direction: Vec2) -> f32 {
    let felt = |ground: Vec2| (to_screen(ground) / Vec2::new(1.0, UPRIGHT)).length();
    direction
        .try_normalize()
        .map_or(1.0, |direction| felt(Vec2::X) / felt(direction))
}

/// Drawing order of something that touches the ground at this position:
/// whatever is lower on the screen covers what is above it.
pub fn depth(ground: Vec2) -> f32 {
    (ground.x + ground.y) * 0.1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screen_and_ground_are_inverse() {
        let point = Vec2::new(12.25, 87.5);
        assert!(to_ground(to_screen(point)).distance(point) < 1e-4);
    }

    #[test]
    fn a_tile_is_twice_as_wide_as_tall() {
        let right = to_screen(Vec2::new(1.0, 0.0));
        let left = to_screen(Vec2::new(0.0, 1.0));
        let bottom = to_screen(Vec2::ONE);
        assert_eq!(right.x - left.x, TILE_WIDTH);
        assert_eq!(-bottom.y, TILE_HEIGHT);
    }

    #[test]
    fn every_direction_looks_almost_as_fast() {
        let look = |ground: Vec2| to_screen(ground.normalize() * haste(ground)).length();
        let (side, up) = (look(Vec2::new(1.0, -1.0)), look(-Vec2::ONE));
        assert!((up / side - UPRIGHT).abs() < 1e-4);
        for step in 0..64 {
            let way = Vec2::from_angle(step as f32 / 64.0 * std::f32::consts::TAU);
            assert!((up - 1e-3..=side + 1e-3).contains(&look(way)), "{way}");
        }
        assert_eq!(haste(Vec2::Y * 3.0), 1.0);
        assert_eq!(haste(Vec2::ZERO), 1.0);
    }

    #[test]
    fn depth_stays_below_the_effect_layer() {
        let corner = Vec2::splat(crate::config::MAP_SIZE as f32);
        assert!(depth(corner) < LAYER_EFFECT);
    }
}
