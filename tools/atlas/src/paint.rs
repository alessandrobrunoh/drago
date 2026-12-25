//! Integer brushes. All coordinates are relative to the canvas anchor, Y down.
use crate::{Point, palette::Color};
use image::{Rgba, RgbaImage};

pub struct Canvas {
    pub image: RgbaImage,
    pub anchor: Point,
}
impl Canvas {
    pub fn new((w, h): Point, anchor: Point) -> Self {
        Self {
            image: RgbaImage::new(w as u32, h as u32),
            anchor,
        }
    }

    pub fn alpha(&mut self, (x, y): Point, [r, g, b]: Color, a: u8) {
        if let Some(pixel) = self
            .image
            .get_pixel_mut_checked((x + self.anchor.0) as u32, (y + self.anchor.1) as u32)
        {
            *pixel = Rgba([r, g, b, a]);
        }
    }

    pub fn dot(&mut self, p: Point, color: Color) {
        self.alpha(p, color, 255);
    }

    pub fn rect(&mut self, (x, y): Point, w: i32, h: i32, color: Color) {
        for j in y..y + h {
            for i in x..x + w {
                self.dot((i, j), color);
            }
        }
    }

    /// Inclusive center and radii. Sample halfway to the next pixel at the rim.
    pub fn oval(&mut self, (x, y): Point, rx: i32, ry: i32, color: Color) {
        let w = (2 * rx + 1).pow(2);
        let h = (2 * ry + 1).pow(2);
        for j in -ry..=ry {
            for i in -rx..=rx {
                if 4 * (i * i * h + j * j * w) <= w * h {
                    self.dot((x + i, y + j), color);
                }
            }
        }
    }

    pub fn line(&mut self, (x, y): Point, (u, v): Point, color: Color) {
        let n = (x - u).abs().max((y - v).abs()).max(1);
        for i in 0..=n {
            let t = i as f32 / n as f32;
            self.dot(
                (
                    x + ((u - x) as f32 * t).round() as i32,
                    y + ((v - y) as f32 * t).round() as i32,
                ),
                color,
            );
        }
    }

    /// Even/odd scan conversion with the perimeter drawn through the vertices.
    pub fn poly(&mut self, points: &[Point], color: Color) {
        let edges = points.iter().zip(points.iter().cycle().skip(1));
        let mut cuts = Vec::new();
        let mut top = i32::MAX;
        let mut bottom = i32::MIN;
        for (&a, &b) in edges.clone() {
            self.line(a, b, color);
            top = top.min(a.1);
            bottom = bottom.max(a.1);
        }
        for y in top..bottom {
            cuts.clear();
            for (&(x1, y1), &(x2, y2)) in edges.clone() {
                if (y1 > y) != (y2 > y) {
                    cuts.push(x1 as f32 + ((y - y1) * (x2 - x1)) as f32 / (y2 - y1) as f32);
                }
            }
            cuts.sort_unstable_by(f32::total_cmp);
            for pair in cuts.as_chunks::<2>().0 {
                for x in pair[0].ceil() as i32..=pair[1].floor() as i32 {
                    self.dot((x, y), color);
                }
            }
        }
    }

    /// Decimal indices into a local palette; dots leave the layer below alone.
    pub fn stamp(&mut self, (x, y): Point, rows: &[&str], colors: &[Color]) {
        for (j, row) in rows.iter().enumerate() {
            for (i, key) in row.bytes().enumerate() {
                if key.is_ascii_digit() {
                    self.dot((x + i as i32, y + j as i32), colors[(key - b'0') as usize]);
                }
            }
        }
    }

    pub fn outline(&mut self, color: Color) {
        let source = self.image.clone();
        for (x, y, pixel) in source.enumerate_pixels() {
            if pixel[3] == 0 {
                continue;
            }
            for (u, v) in [
                (x.wrapping_sub(1), y),
                (x + 1, y),
                (x, y.wrapping_sub(1)),
                (x, y + 1),
            ] {
                if let Some(p) = self.image.get_pixel_mut_checked(u, v)
                    && p[3] == 0
                {
                    *p = Rgba([color[0], color[1], color[2], 255]);
                }
            }
        }
    }

    /// Close gaps of a few pixels between limbs, where the ground would
    /// otherwise shine through as a stray fleck.
    pub fn close_pinholes(&mut self, color: Color) {
        const LARGEST: usize = 6;
        let (w, h) = self.image.dimensions();
        for y in 1..h {
            for x in 1..w {
                // A clear neighbor that was already visited belongs to open ground.
                if self.image[(x, y)][3] != 0
                    || self.image[(x - 1, y)][3] == 0
                    || self.image[(x, y - 1)][3] == 0
                {
                    continue;
                }
                let mut gap = vec![(x, y)];
                let mut next = 0;
                while next < gap.len() && gap.len() <= LARGEST {
                    let (u, v) = gap[next];
                    next += 1;
                    for p in [
                        (u.wrapping_sub(1), v),
                        (u + 1, v),
                        (u, v.wrapping_sub(1)),
                        (u, v + 1),
                    ] {
                        // Past the border counts as open ground.
                        let Some(pixel) = self.image.get_pixel_checked(p.0, p.1) else {
                            gap.resize(LARGEST + 1, p);
                            break;
                        };
                        if pixel[3] == 0 && !gap.contains(&p) {
                            gap.push(p);
                        }
                    }
                }
                if gap.len() <= LARGEST {
                    for (u, v) in gap {
                        self.image[(u, v)] = Rgba([color[0], color[1], color[2], 255]);
                    }
                }
            }
        }
    }

    /// Remove one-pixel flecks left by overlapping cut-outs and rotating parts.
    /// Prefer the most frequent adjacent color; never expand the silhouette.
    pub fn join_clusters(&mut self) {
        let (w, h) = self.image.dimensions();
        let mut neighbors = Vec::with_capacity(8);
        for y in 0..h {
            for x in 0..w {
                let center = self.image[(x, y)];
                if center[3] == 0 {
                    continue;
                }
                neighbors.clear();
                for j in y.saturating_sub(1)..=(y + 1).min(h - 1) {
                    for i in x.saturating_sub(1)..=(x + 1).min(w - 1) {
                        let neighbor = self.image[(i, j)];
                        if (i, j) != (x, y) && neighbor[3] > 0 {
                            neighbors.push(neighbor);
                        }
                    }
                }
                if !neighbors.contains(&center) {
                    self.image[(x, y)] = neighbors
                        .iter()
                        .copied()
                        .max_by_key(|p| neighbors.iter().filter(|q| *q == p).count())
                        .unwrap_or(Rgba([0; 4]));
                }
            }
        }
    }
}
