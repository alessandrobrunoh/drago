//! A tiny renderer for pixel art. Subjects are built from spheres, limbs and
//! triangles in 3D, seen from the isometric camera and colored with few tones.
//! The same model gives every frame, so proportions never change.

use std::ops::{Add, Mul, Sub};

use image::{Rgba, RgbaImage};

use crate::palette::{Color, Ramp};

/// A point: `x` forward, `y` to the right of the subject, `z` up. One unit is
/// about one pixel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

pub const fn at(x: f32, y: f32, z: f32) -> Point {
    Point { x, y, z }
}

impl Add for Point {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        at(self.x + other.x, self.y + other.y, self.z + other.z)
    }
}

impl Sub for Point {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        at(self.x - other.x, self.y - other.y, self.z - other.z)
    }
}

impl Mul<f32> for Point {
    type Output = Self;
    fn mul(self, scale: f32) -> Self {
        at(self.x * scale, self.y * scale, self.z * scale)
    }
}

impl Point {
    pub fn lerp(self, other: Self, t: f32) -> Self {
        self + (other - self) * t
    }

    pub fn length(self) -> f32 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }

    pub fn normalized(self) -> Self {
        self * (1.0 / self.length().max(1e-6))
    }

    fn cross(self, other: Self) -> Self {
        at(
            self.y * other.z - self.z * other.y,
            self.z * other.x - self.x * other.z,
            self.x * other.y - self.y * other.x,
        )
    }

    fn dot(self, other: Self) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }
}

/// The two drawn views. The game mirrors them to get the other two.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    /// Looks towards the bottom right of the screen.
    Front,
    /// Looks towards the top right of the screen.
    Back,
}

impl View {
    pub const ALL: [Self; 2] = [Self::Front, Self::Back];
}

/// How a surface is colored.
#[derive(Clone, Copy)]
pub struct Paint {
    pub ramp: Ramp,
    /// Random change of tone, for leaves, bark and stone.
    pub rough: f32,
    /// Size in pixels of the random spots.
    pub grain: f32,
    /// Added to the light: positive for things that glow.
    pub glow: f32,
}

pub const fn flat(ramp: Ramp) -> Paint {
    Paint {
        ramp,
        rough: 0.0,
        grain: 1.0,
        glow: 0.0,
    }
}

pub const fn rough(ramp: Ramp, rough: f32, grain: f32) -> Paint {
    Paint {
        ramp,
        rough,
        grain,
        glow: 0.0,
    }
}

pub const fn glowing(ramp: Ramp, glow: f32) -> Paint {
    Paint {
        ramp,
        rough: 0.0,
        grain: 1.0,
        glow,
    }
}

const EMPTY: f32 = f32::NEG_INFINITY;
/// Depth gap between two parts that deserves a dark line.
const CREASE: f32 = 5.0;

pub struct Canvas {
    pub width: i32,
    pub height: i32,
    view: View,
    /// Pixel of the point `(0, 0, 0)`, where the subject touches the ground.
    origin: (f32, f32),
    colors: Vec<Option<Color>>,
    /// Distance towards the camera; [`EMPTY`] where nothing is drawn.
    depths: Vec<f32>,
    /// While true, parts hide what is behind them without being drawn.
    pub is_mask: bool,
    /// Direction the light comes from (screen axes, `z` to the viewer).
    pub light: Point,
}

/// Light from the upper left, in front of the subject.
const LIGHT: Point = at(-0.52, -0.66, 0.54);
/// Light for characters: almost in front, because they look to the right and
/// their face must be readable.
pub const FACE_LIGHT: Point = at(0.16, -0.62, 0.77);

impl Canvas {
    pub fn new(width: i32, height: i32, view: View, origin: (f32, f32)) -> Self {
        let size = (width * height) as usize;
        Self {
            width,
            height,
            view,
            origin,
            colors: vec![None; size],
            depths: vec![EMPTY; size],
            is_mask: false,
            light: LIGHT,
        }
    }

    fn shade(&self, normal: Point) -> f32 {
        normal.dot(self.light).max(0.0) * 0.86 + 0.12
    }

    /// Screen position and depth of a point.
    fn project(&self, point: Point) -> Point {
        let (gx, gy) = match self.view {
            View::Front => (point.x, point.y),
            View::Back => (point.y, -point.x),
        };
        const SIDE: f32 = std::f32::consts::FRAC_1_SQRT_2;
        const UP: f32 = 0.866;
        at(
            self.origin.0 + (gx - gy) * SIDE,
            self.origin.1 + (gx + gy) * SIDE * 0.5 - point.z * UP,
            (gx + gy) * SIDE * UP + point.z * 0.5,
        )
    }

    fn index(&self, x: i32, y: i32) -> Option<usize> {
        ((0..self.width).contains(&x) && (0..self.height).contains(&y))
            .then(|| (y * self.width + x) as usize)
    }

    fn put(&mut self, x: i32, y: i32, depth: f32, light: f32, paint: &Paint) {
        let Some(index) = self.index(x, y) else {
            return;
        };
        if depth <= self.depths[index] {
            return;
        }
        self.depths[index] = depth;
        if self.is_mask {
            self.colors[index] = None;
            return;
        }
        let spot = hash(
            (x as f32 / paint.grain).floor() as i32,
            (y as f32 / paint.grain).floor() as i32,
        );
        let tone = light + paint.glow + (spot - 0.5) * paint.rough;
        self.colors[index] = Some(tone_of(&paint.ramp, tone));
    }

    pub fn ball(&mut self, center: Point, radius: f32, paint: Paint) {
        let middle = self.project(center);
        let reach = radius.ceil() as i32 + 1;
        let (cx, cy) = (middle.x.floor() as i32, middle.y.floor() as i32);
        for y in cy - reach..=cy + reach {
            for x in cx - reach..=cx + reach {
                let nx = (x as f32 + 0.5 - middle.x) / radius;
                let ny = (y as f32 + 0.5 - middle.y) / radius;
                let flat = nx * nx + ny * ny;
                if flat > 1.0 {
                    continue;
                }
                let nz = (1.0 - flat).sqrt();
                let light = self.shade(at(nx, ny, nz));
                self.put(x, y, middle.z + nz * radius, light, &paint);
            }
        }
    }

    /// A tapered limb, drawn as a row of close spheres.
    pub fn limb(&mut self, from: Point, to: Point, start: f32, end: f32, paint: Paint) {
        let steps = ((to - from).length() / 0.7).ceil().max(1.0) as i32;
        for step in 0..=steps {
            let t = step as f32 / steps as f32;
            let radius = start + (end - start) * t;
            self.ball(from.lerp(to, t), radius, paint);
        }
    }

    pub fn triangle(&mut self, corners: [Point; 3], paint: Paint) {
        let [a, b, c] = corners.map(|corner| self.project(corner));
        let mut normal = (b - a).cross(c - a).normalized();
        if normal.z < 0.0 {
            normal = normal * -1.0;
        }
        let light = self.shade(normal);
        let area = (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y);
        if area.abs() < 0.01 {
            return;
        }
        let xs = [a.x, b.x, c.x];
        let ys = [a.y, b.y, c.y];
        let low = |values: [f32; 3]| values.into_iter().fold(f32::MAX, f32::min).floor() as i32;
        let high = |values: [f32; 3]| values.into_iter().fold(f32::MIN, f32::max).ceil() as i32;
        for y in low(ys)..=high(ys) {
            for x in low(xs)..=high(xs) {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let v = ((px - a.x) * (c.y - a.y) - (c.x - a.x) * (py - a.y)) / area;
                let w = ((b.x - a.x) * (py - a.y) - (px - a.x) * (b.y - a.y)) / area;
                if v < 0.0 || w < 0.0 || v + w > 1.0 {
                    continue;
                }
                let depth = a.z + (b.z - a.z) * v + (c.z - a.z) * w;
                self.put(x, y, depth, light, &paint);
            }
        }
    }

    pub fn quad(&mut self, corners: [Point; 4], paint: Paint) {
        let [a, b, c, d] = corners;
        self.triangle([a, b, c], paint);
        self.triangle([a, c, d], paint);
    }

    /// Paints a single pixel over whatever is there, at a projected point.
    pub fn dot(&mut self, point: Point, shift: (i32, i32), color: Color) {
        let spot = self.project(point);
        let (x, y) = (
            spot.x.floor() as i32 + shift.0,
            spot.y.floor() as i32 + shift.1,
        );
        self.pixel(x, y, color);
    }

    pub fn pixel(&mut self, x: i32, y: i32, color: Color) {
        if let Some(index) = self.index(x, y)
            && !self.is_mask
        {
            self.colors[index] = Some(color);
            self.depths[index] = self.depths[index].max(0.0);
        }
    }

    /// Adds the dark lines around the subject and between overlapping parts.
    pub fn finish(mut self) -> RgbaImage {
        self.crease();
        self.outline();
        let mut image = RgbaImage::new(self.width as u32, self.height as u32);
        for (index, color) in self.colors.iter().enumerate() {
            if let Some([r, g, b]) = color {
                let (x, y) = (index as i32 % self.width, index as i32 / self.width);
                image.put_pixel(x as u32, y as u32, Rgba([*r, *g, *b, 255]));
            }
        }
        image
    }

    /// Same as [`Canvas::finish`] without lines, for lights and sparks.
    pub fn finish_soft(self) -> RgbaImage {
        let mut image = RgbaImage::new(self.width as u32, self.height as u32);
        for (pixel, color) in image.pixels_mut().zip(&self.colors) {
            if let Some([r, g, b]) = color {
                *pixel = Rgba([*r, *g, *b, 255]);
            }
        }
        image
    }

    fn neighbors(&self, index: usize) -> impl Iterator<Item = usize> + use<> {
        let (width, height) = (self.width, self.height);
        let (x, y) = (index as i32 % width, index as i32 / width);
        [(1, 0), (-1, 0), (0, 1), (0, -1)]
            .into_iter()
            .map(move |(dx, dy)| (x + dx, y + dy))
            .filter(move |&(x, y)| (0..width).contains(&x) && (0..height).contains(&y))
            .map(move |(x, y)| (y * width + x) as usize)
    }

    fn crease(&mut self) {
        let before = self.colors.clone();
        for index in 0..before.len() {
            let Some(color) = before[index] else { continue };
            let is_behind = self
                .neighbors(index)
                .any(|n| before[n].is_some() && self.depths[n] - self.depths[index] > CREASE);
            if is_behind {
                self.colors[index] = Some(darken(color, 0.55));
            }
        }
    }

    fn outline(&mut self) {
        let before = self.colors.clone();
        for index in 0..before.len() {
            if before[index].is_some() {
                continue;
            }
            // A hidden body in front of the subject must not get a line.
            let edge = self
                .neighbors(index)
                .filter(|&n| before[n].is_some() && self.depths[n] > self.depths[index])
                .find_map(|n| before[n]);
            if let Some(color) = edge {
                self.colors[index] = Some(darken(color, 0.28));
            }
        }
    }
}

pub fn tone_of(ramp: &Ramp, light: f32) -> Color {
    ramp[((light * 5.0).floor() as i32).clamp(0, 4) as usize]
}

/// Darker and slightly violet, so that shadows are never plain black.
pub fn darken([r, g, b]: Color, keep: f32) -> Color {
    let mix = |value: u8, shadow: f32| (value as f32 * keep + shadow * (1.0 - keep)) as u8;
    [mix(r, 26.0), mix(g, 16.0), mix(b, 38.0)]
}

/// Repeatable random value in `0.0..1.0` for a cell.
pub fn hash(x: i32, y: i32) -> f32 {
    let mut value = (x as u32)
        .wrapping_mul(0x9E37_79B1)
        .wrapping_add((y as u32).wrapping_mul(0x85EB_CA77));
    value = (value ^ (value >> 15)).wrapping_mul(0x2C1B_3C6D);
    value = (value ^ (value >> 12)).wrapping_mul(0x297A_2D39);
    ((value ^ (value >> 15)) >> 8) as f32 / (1u32 << 24) as f32
}

/// Value between -1 and 1 that repeats every full `phase`.
pub fn wave(phase: f32) -> f32 {
    (phase * std::f32::consts::TAU).sin()
}

/// Interpolates a list of key values, one per frame.
pub fn key(values: &[f32], frame: usize) -> f32 {
    values[frame.min(values.len() - 1)]
}
