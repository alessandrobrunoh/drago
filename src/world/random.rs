//! Random numbers and noise written here on purpose: updating an external
//! library must never change the generated map.

use bevy::prelude::*;

/// Small deterministic generator (SplitMix64).
#[derive(Resource, Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    pub const fn new(seed: u64) -> Self {
        Self(seed)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        mix(self.0)
    }

    /// Uniform value in `0.0..1.0`.
    pub fn unit(&mut self) -> f32 {
        to_unit(self.next_u64())
    }

    /// Uniform value in `0..count`. `count` must be greater than zero.
    pub fn below(&mut self, count: usize) -> usize {
        (self.next_u64() % count as u64) as usize
    }

    pub fn pick<T: Copy>(&mut self, options: &[T]) -> T {
        options[self.below(options.len())]
    }
}

const fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn to_unit(bits: u64) -> f32 {
    (bits >> 40) as f32 / (1u64 << 24) as f32
}

/// Value in `0.0..1.0` that depends only on the seed and the cell.
pub fn cell(seed: u64, x: i32, y: i32) -> f32 {
    let key = ((x as u32 as u64) << 32) | y as u32 as u64;
    to_unit(mix(mix(seed ^ 0xA076_1D64_78BD_642F).wrapping_add(key)))
}

/// Smooth noise in `0.0..1.0`: interpolates the random values of nearby cells.
pub fn noise(seed: u64, x: f32, y: f32) -> f32 {
    let (cx, cy) = (x.floor(), y.floor());
    let smooth = |t: f32| t * t * (3.0 - 2.0 * t);
    let (tx, ty) = (smooth(x - cx), smooth(y - cy));
    let (cx, cy) = (cx as i32, cy as i32);
    let top = cell(seed, cx, cy).lerp(cell(seed, cx + 1, cy), tx);
    let bottom = cell(seed, cx, cy + 1).lerp(cell(seed, cx + 1, cy + 1), tx);
    top.lerp(bottom, ty)
}

/// Three layers of [`noise`], for shapes with both large and small details.
pub fn layered_noise(seed: u64, x: f32, y: f32) -> f32 {
    (noise(seed, x, y) * 4.0
        + noise(seed ^ 1, x * 2.0, y * 2.0) * 2.0
        + noise(seed ^ 2, x * 4.0, y * 4.0))
        / 7.0
}
