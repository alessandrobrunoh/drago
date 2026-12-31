//! Drawings of few pixels made again large, with round borders: each colour is a
//! flat shape, as if it was cut out of paper.
use image::{Rgba, RgbaImage};

/// Pixels of the new picture for each one of the old, on each side.
pub const TIMES: u32 = 6;
/// Points looked at in each new pixel, on each side: their middle makes the
/// borders soft.
const POINTS: usize = 2;
const STEPS: usize = TIMES as usize * POINTS;
/// How far a pixel counts, in pixels: more is rounder, and loses the thin lines.
const REACH: f64 = 0.62;
/// Neighbours looked at on each side.
const NEAR: i32 = 2;
const SPAN: usize = NEAR as usize * 2 + 1;

/// How much each neighbour counts for a point inside a pixel.
fn weights(step: usize) -> [f64; SPAN] {
    const PARTS: i32 = 8;
    let at = (step as f64 + 0.5) / STEPS as f64;
    std::array::from_fn(|near| {
        let left = f64::from(near as i32 - NEAR);
        (0..PARTS)
            .map(|part| left + (f64::from(part) + 0.5) / f64::from(PARTS) - at)
            .map(|away| (-away * away / (2.0 * REACH * REACH)).exp())
            .sum()
    })
}

pub fn smooth(small: &RgbaImage) -> RgbaImage {
    let (width, height) = small.dimensions();
    let weights: Vec<_> = (0..STEPS).map(weights).collect();
    // Beyond the border it goes on in the same way.
    let pixel = |x: i32, y: i32| {
        let x = x.clamp(0, width as i32 - 1) as u32;
        let y = y.clamp(0, height as i32 - 1) as u32;
        let pixel = small.get_pixel(x, y).0;
        if pixel[3] < 128 { [0; 4] } else { pixel }
    };
    // The colour that counts most at a point.
    let winner = |x: usize, y: usize| {
        let (across, down) = (&weights[x % STEPS], &weights[y % STEPS]);
        let (x, y) = ((x / STEPS) as i32, (y / STEPS) as i32);
        let mut votes: Vec<([u8; 4], f64)> = Vec::with_capacity(SPAN * SPAN);
        for (row, down) in (y - NEAR..).zip(down) {
            for (column, across) in (x - NEAR..).zip(across) {
                let color = pixel(column, row);
                match votes.iter_mut().find(|vote| vote.0 == color) {
                    Some(vote) => vote.1 += across * down,
                    None => votes.push((color, across * down)),
                }
            }
        }
        let best = votes.into_iter().max_by(|a, b| a.1.total_cmp(&b.1));
        best.map_or([0; 4], |vote| vote.0)
    };
    RgbaImage::from_fn(width * TIMES, height * TIMES, |x, y| {
        let mut sum = [0_u32; 4];
        for index in 0..POINTS * POINTS {
            let (column, row) = (index % POINTS, index / POINTS);
            let color = winner(x as usize * POINTS + column, y as usize * POINTS + row);
            if color[3] > 0 {
                for (sum, part) in sum.iter_mut().zip(color) {
                    *sum += u32::from(part);
                }
            }
        }
        let points = (POINTS * POINTS) as u32;
        let seen = sum[3].div_ceil(255).max(1);
        Rgba([
            (sum[0] / seen) as u8,
            (sum[1] / seen) as u8,
            (sum[2] / seen) as u8,
            (sum[3] / points) as u8,
        ])
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_square_loses_its_corners_and_keeps_its_middle() {
        let red = Rgba([200, 30, 40, 255]);
        let small = RgbaImage::from_fn(8, 8, |x, y| {
            if (2..6).contains(&x) && (2..6).contains(&y) {
                red
            } else {
                Rgba([0; 4])
            }
        });
        let large = smooth(&small);
        assert_eq!(large.dimensions(), (8 * TIMES, 8 * TIMES));
        assert_eq!(*large.get_pixel(4 * TIMES, 4 * TIMES), red);
        assert_eq!(large.get_pixel(2 * TIMES, 2 * TIMES)[3], 0);
        assert_eq!(large.get_pixel(4 * TIMES, 2 * TIMES + 1)[3], 255);
    }

    #[test]
    fn what_is_full_stays_full_up_to_the_border() {
        let small = RgbaImage::from_pixel(3, 3, Rgba([9, 8, 7, 255]));
        assert!(smooth(&small).pixels().all(|it| it.0 == [9, 8, 7, 255]));
    }
}
