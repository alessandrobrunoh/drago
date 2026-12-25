//! Turns a generated image into real pixel art that fits an existing frame.
//!
//! A file named `<group>_<index>@<columns>x<rows>.png` in `art/source` replaces
//! the frames drawn by code: cells are read left to right, top to bottom.

use std::{collections::HashMap, path::Path};

use image::{Rgba, RgbaImage, imageops};

use crate::palette;

const OPAQUE: u8 = 128;

/// Looks for a replacement and returns its cells, or None when there is no file.
pub fn replacement(
    folder: &Path,
    group: &str,
    index: usize,
    like: &[RgbaImage],
) -> Result<Option<Vec<RgbaImage>>, String> {
    let prefix = format!("{}_{index}@", group.to_lowercase());
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Ok(None);
    };
    let mut entries: Vec<_> = entries.flatten().collect();
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(grid) = name
            .strip_prefix(&prefix)
            .and_then(|rest| rest.strip_suffix(".png"))
        else {
            continue;
        };
        let (columns, rows) = grid
            .split_once('x')
            .and_then(|(c, r)| Some((c.parse::<u32>().ok()?, r.parse::<u32>().ok()?)))
            .filter(|(c, r)| *c > 0 && *r > 0)
            .ok_or_else(|| format!("{name}: expected <columns>x<rows> after the @"))?;
        if (columns * rows) as usize != like.len() {
            return Err(format!("{name}: {} frames are needed", like.len()));
        }
        let image = image::open(entry.path())
            .map_err(|error| format!("{name}: {error}"))?
            .into_rgba8();
        return Ok(Some(fit(&image, columns, rows, like)));
    }
    Ok(None)
}

type Bounds = (u32, u32, u32, u32);

fn bounds(image: &RgbaImage) -> Option<Bounds> {
    let mut found: Option<Bounds> = None;
    for (x, y, pixel) in image.enumerate_pixels() {
        if pixel[3] >= OPAQUE {
            let (left, top, right, bottom) = found.unwrap_or((x, y, x, y));
            found = Some((left.min(x), top.min(y), right.max(x), bottom.max(y)));
        }
    }
    found
}

fn union(all: impl Iterator<Item = Bounds>) -> Option<Bounds> {
    all.reduce(|a, b| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3)))
}

/// Every cell gets the same scale and shift, so the subject does not jump.
fn fit(image: &RgbaImage, columns: u32, rows: u32, like: &[RgbaImage]) -> Vec<RgbaImage> {
    let (width, height) = (image.width() / columns, image.height() / rows);
    let cells: Vec<RgbaImage> = (0..rows)
        .flat_map(|row| (0..columns).map(move |column| (column, row)))
        .map(|(column, row)| {
            imageops::crop_imm(image, column * width, row * height, width, height).to_image()
        })
        .collect();
    let (Some(from), Some(to)) = (
        union(cells.iter().filter_map(bounds)),
        union(like.iter().filter_map(bounds)),
    ) else {
        return cells;
    };
    let scale = (from.3 - from.1 + 1) as f32 / (to.3 - to.1 + 1) as f32;
    let middle = (from.0 + from.2 + 1) as f32 / 2.0;
    let target = (to.0 + to.2 + 1) as f32 / 2.0;
    cells
        .iter()
        .zip(like)
        .map(|(cell, like)| {
            RgbaImage::from_fn(like.width(), like.height(), |x, y| {
                let left = middle + (x as f32 - target) * scale;
                let top = from.3 as f32 + 1.0 + (y as f32 - to.3 as f32 - 1.0) * scale;
                dominant(cell, left, top, scale)
            })
        })
        .collect()
}

/// Most common palette color in a square of the source: averaging would blur it.
fn dominant(cell: &RgbaImage, left: f32, top: f32, size: f32) -> Rgba<u8> {
    let mut votes: HashMap<palette::Color, u32> = HashMap::new();
    let mut empty = 0;
    let span =
        |start: f32| start.round() as i64..(start + size).round().max(start.round() + 1.0) as i64;
    for y in span(top) {
        for x in span(left) {
            let is_inside = x >= 0 && y >= 0 && x < cell.width().into() && y < cell.height().into();
            match is_inside.then(|| cell.get_pixel(x as u32, y as u32)) {
                Some(Rgba([r, g, b, a])) if *a >= OPAQUE => {
                    *votes.entry(nearest([*r, *g, *b])).or_default() += 1;
                }
                _ => empty += 1,
            }
        }
    }
    let total: u32 = votes.values().sum();
    // Ties are broken by color, so that the result never changes between runs.
    match votes
        .into_iter()
        .max_by_key(|&(color, count)| (count, color))
    {
        Some(([r, g, b], _)) if total >= empty => Rgba([r, g, b, 255]),
        _ => Rgba([0; 4]),
    }
}

fn nearest(color: palette::Color) -> palette::Color {
    let distance = |other: &palette::Color| {
        let gap = |i: usize| i32::from(color[i]) - i32::from(other[i]);
        // The eye is most sensitive to green and least to blue.
        3 * gap(0) * gap(0) + 6 * gap(1) * gap(1) + gap(2) * gap(2)
    };
    palette::ALL
        .iter()
        .flatten()
        .copied()
        .min_by_key(distance)
        .unwrap_or(color)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(width: u32, height: u32, from: (u32, u32), size: (u32, u32)) -> RgbaImage {
        let [r, g, b] = palette::TEAL[2];
        RgbaImage::from_fn(width, height, |x, y| {
            let is_inside =
                (from.0..from.0 + size.0).contains(&x) && (from.1..from.1 + size.1).contains(&y);
            Rgba(if is_inside {
                [r + 3, g, b, 255]
            } else {
                [0; 4]
            })
        })
    }

    #[test]
    fn a_large_image_lands_on_the_old_frame() {
        let like = vec![block(32, 32, (12, 10), (8, 16))];
        let large = block(256, 256, (64, 64), (64, 128));
        let result = fit(&large, 1, 1, &like);
        assert_eq!(bounds(&result[0]), bounds(&like[0]));
        let [r, g, b] = palette::TEAL[2];
        assert_eq!(*result[0].get_pixel(16, 18), Rgba([r, g, b, 255]));
    }
}
