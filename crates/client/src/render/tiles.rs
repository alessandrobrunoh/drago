//! Draws the ground of a tile. Where it meets another kind of ground, another
//! height or the void, its picture is cut into columns one art pixel wide that
//! follow a curve, so that nothing looks made of squares.

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

use super::{atlas::Frame, atlas::Sheet, dungeons, frames};
use crate::{
    config::MAP_SEED,
    world::{
        grid::{Ground, Map, Tile},
        heights::{Blend, FLOOR, HIGHEST, floor_of},
        iso::{STEP_HEIGHT, TILE_HEIGHT, TILE_WIDTH, to_screen},
        random::{cell, layered_noise},
    },
};

/// Floors that the ground can have, the plain included.
pub(super) const FLOORS: usize = (HIGHEST / FLOOR) as usize + 1;
/// Pixels from a floor to the next one.
const FLOOR_HEIGHT: f32 = FLOOR as f32 * STEP_HEIGHT;
/// Width of the strips [`frames::FACES`] and [`frames::HANGS`].
const STRIP: i32 = 192;

/// Collects rectangles of the same image into one mesh.
#[derive(Default)]
pub(super) struct Quads {
    positions: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl Quads {
    pub(super) fn push(&mut self, frame: &Frame, at: Vec2, light: f32) {
        self.quad(frame.bounds(at), frame.rect(), light);
    }

    /// Part of one column of a picture. `from` counts from the anchor of the
    /// picture, and is drawn with its top left corner at a position.
    fn column(&mut self, frame: &Frame, from: IVec2, length: i32, at: Vec2, light: f32) {
        let first = from + IVec2::new(frame.ax.into(), frame.ay.into());
        // What was trimmed is empty.
        let top = first.y.max(0);
        let end = (first.y + length).min(frame.h.into());
        if top >= end || !(0..i32::from(frame.w)).contains(&first.x) {
            return;
        }
        let part = IVec2::new(first.x, top).as_vec2();
        let size = Vec2::new(1.0, (end - top) as f32);
        let place = at - Vec2::new(0.0, (top - first.y) as f32);
        let from = frame.rect().min + part;
        self.quad(
            Rect::from_corners(place, place + size * Vec2::new(1.0, -1.0)),
            Rect::from_corners(from, from + size),
            light,
        );
    }

    fn quad(&mut self, area: Rect, part: Rect, light: f32) {
        let (width, height) = frames::SHEET_SIZES[Sheet::Environment as usize];
        let sheet = Vec2::new(width.into(), height.into());
        let (from, to) = (part.min / sheet, part.max / sheet);
        let first = self.positions.len() as u32;
        self.positions.extend([
            [area.min.x, area.max.y, 0.0],
            [area.max.x, area.max.y, 0.0],
            [area.max.x, area.min.y, 0.0],
            [area.min.x, area.min.y, 0.0],
        ]);
        self.uvs.extend([
            [from.x, from.y],
            [to.x, from.y],
            [to.x, to.y],
            [from.x, to.y],
        ]);
        self.colors.extend([[light, light, light, 1.0]; 4]);
        self.indices
            .extend([0, 3, 2, 0, 2, 1].map(|corner| first + corner));
    }

    pub(super) fn is_empty(&self) -> bool {
        self.positions.is_empty()
    }

    /// Space taken on the screen.
    pub(super) fn bounds(&self) -> Rect {
        let points = self.positions.iter().map(|[x, y, _]| Vec2::new(*x, *y));
        points.fold(Rect::EMPTY, |area, point| area.union_point(point))
    }

    pub(super) fn append(&mut self, other: Self) {
        let first = self.positions.len() as u32;
        self.positions.extend(other.positions);
        self.uvs.extend(other.uvs);
        self.colors.extend(other.colors);
        self.indices
            .extend(other.indices.into_iter().map(|index| first + index));
    }

    pub(super) fn into_mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        .with_inserted_indices(Indices::U32(self.indices))
    }
}

/// Pictures to draw one over the other. A higher floor always covers a lower
/// one, wherever it is, so the ground of the whole view is drawn floor by floor.
#[derive(Default)]
pub(super) struct Layers {
    /// Rock that hangs under the island.
    pub(super) hangs: Quads,
    /// Faces and ground of each floor, then what lies on it.
    pub(super) floors: [(Quads, Quads); FLOORS],
}

/// What is seen at a point of the ground.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Spot {
    floor: u8,
    /// Row of [`frames::TILES`], or `None` in the void.
    ground: Option<usize>,
}

/// The ground on a tile and right around it.
struct Patch<'a> {
    map: &'a Map,
    at: IVec2,
    tile: Tile,
    floors: Blend,
    /// How much of each kind of ground there is, floor by floor.
    kinds: Vec<(Spot, Blend)>,
}

impl<'a> Patch<'a> {
    fn new(map: &'a Map, at: IVec2, tile: Tile) -> Self {
        let mut kinds: Vec<(Spot, Blend)> = Vec::new();
        for y in -2..=2 {
            for x in -2..=2 {
                let near = at + IVec2::new(x, y);
                let Some(tile) = map.tile(near) else {
                    continue;
                };
                if tile.stairs().is_some() {
                    continue;
                }
                let spot = Spot {
                    floor: tile.height() / FLOOR,
                    ground: (!tile.is_void()).then(|| material(map, near, tile)),
                };
                let index = kinds.iter().position(|(kind, _)| *kind == spot);
                let index = index.unwrap_or_else(|| {
                    kinds.push((spot, Blend::default()));
                    kinds.len() - 1
                });
                // Each tile also counts, less, for those around it.
                for cy in 0..3 {
                    for cx in 0..3 {
                        let far = IVec2::new(cx - 1 - x, cy - 1 - y).abs();
                        if far.max_element() <= 1 {
                            let own = if far == IVec2::ZERO { 0.15 } else { 0.0 };
                            let weight = f32::from(4_u8 >> far.element_sum()) / 16.0;
                            kinds[index].1.0[cy as usize][cx as usize] += weight + own;
                        }
                    }
                }
            }
        }
        Self {
            map,
            at,
            tile,
            floors: map.floors(at),
            kinds,
        }
    }

    /// Whether there is a single kind of ground everywhere.
    fn is_plain(&self) -> bool {
        self.kinds.len() == 1 && self.map.is_flat(self.at)
    }

    /// Position of the middle of a pixel, from the back corner of the tile.
    fn inside(pixel: IVec2) -> Vec2 {
        let across = (pixel.x as f32 + 0.5) / (TILE_WIDTH / 2.0) - 1.0;
        let down = (pixel.y as f32 + 0.5) / (TILE_HEIGHT / 2.0);
        Vec2::new(down + across, down - across) / 2.0
    }

    fn is_stairs(&self, inside: Vec2) -> bool {
        let at = self.at + inside.floor().as_ivec2();
        self.map
            .tile(at)
            .is_some_and(|tile| tile.stairs().is_some())
    }

    fn spot(&self, pixel: IVec2) -> Spot {
        let inside = Self::inside(pixel);
        // The ground of this tile touches the stairs, without missing pixels.
        let is_by_stairs = || {
            let mut ways = [Vec2::X, Vec2::Y].into_iter();
            ways.any(|way| self.is_stairs(inside + way * 0.08))
        };
        let floor = if inside.floor() == Vec2::ZERO && is_by_stairs() {
            self.tile.height() / FLOOR
        } else {
            floor_of(self.floors.at(inside))
        };
        let place = self.at * 24;
        let place = IVec2::new(place.x - place.y, (place.x + place.y) / 2) + pixel;
        let ground = self
            .kinds
            .iter()
            .filter(|(kind, _)| kind.floor == floor)
            .map(|(kind, blend)| {
                // Tufts and pebbles over the line. Masonry is cut better.
                let is_loose = kind
                    .ground
                    .is_some_and(|row| row != PAVED && row != CITY && !dungeons::is_smooth(row));
                let tuft = cell(MAP_SEED ^ 21, place.x.div_euclid(3), place.y.div_euclid(2));
                let more = if is_loose { 0.1 * tuft } else { 0.05 };
                (kind.ground, blend.at(inside) + more)
            })
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map_or_else(
                || Some(material(self.map, self.at, self.tile)),
                |(ground, _)| ground,
            );
        Spot { floor, ground }
    }

    /// Whether the edge of a floor falls straight down on the screen beside a
    /// pixel, with nothing but lower ground on that side: neither the edge in
    /// front, nor the face of a piece that sticks out behind.
    fn is_side(&self, pixel: IVec2, floor: u8) -> bool {
        let is_lower = |x: i32, y: i32| {
            let at = self.at.as_vec2() + Self::inside(pixel + IVec2::new(x, y));
            self.map.height(at) < f32::from(floor * FLOOR)
        };
        let is_open = |side: i32| (0..=4).all(|up| is_lower(side, -6 * up));
        self.spot(pixel + IVec2::new(0, 3)).floor >= floor
            && [-1, 1]
                .into_iter()
                .any(|side| self.spot(pixel + IVec2::new(side, 0)).floor < floor && is_open(side))
    }

    /// How much light a face takes at a point of its edge, given where it goes
    /// down: from the bottom left of the screen, most of all.
    fn shade(&self, pixel: IVec2, blend: &Blend) -> f32 {
        const TONES: f32 = 6.0;
        let down = -blend.slope(Self::inside(pixel)).normalize_or(-Vec2::ONE);
        let sun = (down.y - down.x) * std::f32::consts::FRAC_1_SQRT_2;
        0.78 + 0.26 * (sun * TONES).round() / TONES
    }
}

/// Adds a tile to the picture.
pub(super) fn draw_tile(layers: &mut Layers, map: &Map, at: IVec2, tile: Tile) {
    if let Some(slope) = tile.stairs() {
        let (faces, _) = &mut layers.floors[usize::from(tile.height() / FLOOR) + 1];
        let corner = tile_corner(at) + Vec2::new(0.0, f32::from(tile.height()) * STEP_HEIGHT);
        let look = (cell(MAP_SEED ^ 13, at.x, at.y) * 4.0) as usize;
        let light = light(at, tile.height().into());
        faces.push(&frames::STAIRS[slope as usize][look], corner, light);
        for (side, offset) in [IVec2::Y, IVec2::X].into_iter().enumerate() {
            let Some(next) = map.tile(at + offset) else {
                continue;
            };
            let is_open = next.stairs().is_none() && !map.is_joined(at, at + offset);
            let drop = tile.height().saturating_sub(next.height());
            for step in 0..if is_open { drop } else { 0 } {
                let top = corner - Vec2::new(0.0, f32::from(step) * STEP_HEIGHT);
                faces.push(&frames::LOW_WALLS[side][look], top, light);
            }
        }
        return;
    }
    let patch = Patch::new(map, at, tile);
    let floor = usize::from(tile.height() / FLOOR);
    if patch.is_plain() {
        if !tile.is_void() {
            let corner = tile_corner(at) + Vec2::new(0.0, floor as f32 * FLOOR_HEIGHT);
            let frame = &frames::TILES[material(map, at, tile)][tile.variant()];
            let light = light(at, tile.height().into());
            layers.floors[floor].0.push(frame, corner, light);
        }
        return;
    }
    for x in 1..TILE_WIDTH as i32 - 1 {
        draw_column(layers, &patch, x);
    }
}

fn draw_column(layers: &mut Layers, patch: &Patch, x: i32) {
    let corner = tile_corner(patch.at);
    let place = |y: i32, floor: u8| {
        corner + Vec2::new(x as f32, f32::from(floor) * FLOOR_HEIGHT - y as f32)
    };
    let strip = (corner.x as i32 + x).rem_euclid(STRIP);
    // Rows of the diamond in this column.
    let half = (x.min(TILE_WIDTH as i32 - 1 - x) - 1) / 2;
    let (top, end) = (11 - half, 13 + half);
    let mut above = patch.spot(IVec2::new(x, top - 1));
    let mut start = top;
    let mut spot = patch.spot(IVec2::new(x, top));
    let is_stairs = |y: i32| patch.is_stairs(Patch::inside(IVec2::new(x, y)));
    let is_cliff = !patch.map.is_flat(patch.at);
    for y in top..end {
        let light = light(patch.at, f32::from(spot.floor * FLOOR));
        // Where something else begins, seen from its first row.
        if y == start && above != spot && spot.ground.is_some() {
            let (_, over) = &mut layers.floors[usize::from(spot.floor)];
            let is_edge = above.floor < spot.floor || above.ground.is_none();
            if is_edge && !is_stairs(y - 1) {
                let ridge = &frames::RIDGES[0][0];
                over.column(ridge, IVec2::ZERO, 3, place(y, spot.floor), light);
            } else if above.floor == spot.floor && grows_over(above.ground, spot.ground) {
                // Grass throws a little shade on the lower ground in front.
                let shade = &frames::SHADOW_FOOT[0][0];
                let from = IVec2::new(0, 4);
                over.column(shade, from, 2, place(y, spot.floor), 1.0);
            }
        } else if is_cliff && patch.is_side(IVec2::new(x, y), spot.floor) {
            let (_, over) = &mut layers.floors[usize::from(spot.floor)];
            let line = &frames::RIDGES[0][0];
            over.column(line, IVec2::ZERO, 1, place(y, spot.floor), light);
        }
        let next = patch.spot(IVec2::new(x, y + 1));
        let is_last = y + 1 == end;
        if next == spot && !is_last {
            continue;
        }
        if let Some(ground) = spot.ground {
            let frame = &frames::TILES[ground][patch.tile.variant()];
            let at = place(start, spot.floor);
            let (tops, _) = &mut layers.floors[usize::from(spot.floor)];
            tops.column(frame, IVec2::new(x, start), y + 1 - start, at, light);
            let pixel = IVec2::new(x, y);
            if next.ground.is_none() && spot.floor == next.floor {
                let land = patch.kinds.iter().find(|(kind, _)| kind.ground.is_none());
                let shade = land.map_or(1.0, |(_, void)| {
                    // The void grows where the land goes down.
                    let mut land = *void;
                    land.0
                        .as_flattened_mut()
                        .iter_mut()
                        .for_each(|part| *part = -*part);
                    patch.shade(pixel, &land)
                });
                let frame = &frames::HANGS[0][0];
                let from = IVec2::new(strip, 0);
                let length = frame.h.into();
                layers
                    .hangs
                    .column(frame, from, length, place(y + 1, spot.floor), light * shade);
            }
            if next.floor < spot.floor && is_stairs(y + 1) {
                // The stairs begin a little lower.
                let frame = &frames::STAIRS[0][0];
                let from = IVec2::new(24, 12);
                let (faces, _) = &mut layers.floors[usize::from(spot.floor)];
                faces.column(frame, from, 2, place(y + 1, spot.floor), light);
            } else if next.floor < spot.floor {
                let shade = patch.shade(pixel, &patch.floors);
                for floor in next.floor + 1..=spot.floor {
                    let frame = &frames::FACES[face(ground)][0];
                    let from = IVec2::new((strip + i32::from(floor) * 67) % STRIP, 0);
                    let (faces, _) = &mut layers.floors[usize::from(floor)];
                    let length = frame.h.into();
                    faces.column(frame, from, length, place(y + 1, floor), light * shade);
                }
                let (_, over) = &mut layers.floors[usize::from(next.floor)];
                let shadow = &frames::SHADOW_FOOT[0][0];
                over.column(shadow, IVec2::ZERO, 9, place(y + 1, next.floor), 1.0);
            }
        }
        above = spot;
        spot = next;
        start = y + 1;
    }
}

/// Top left corner of the picture of a tile, on the plain.
fn tile_corner(at: IVec2) -> Vec2 {
    to_screen(at.as_vec2()) - Vec2::new(TILE_WIDTH / 2.0, 0.0)
}

/// Row of [`frames::TILES`] with the slabs of arenas and towers.
const PAVED: usize = 8;

/// Row of [`frames::TILES`] with the paving of the city.
const CITY: usize = 10;

/// Row of [`frames::TILES`].
fn material(map: &Map, at: IVec2, tile: Tile) -> usize {
    if let Some(row) = dungeons::ground(at, tile.ground() == Ground::Path) {
        return row;
    }
    let zone = tile.zone() as usize;
    match tile.ground() {
        Ground::Wild => zone,
        Ground::Path if map.is_paved(at) => CITY,
        Ground::Path => 4 + zone,
        Ground::Arena => PAVED,
        Ground::Sky => 9,
    }
}

/// Row of [`frames::FACES`] under a kind of ground.
fn face(ground: usize) -> usize {
    match ground {
        PAVED | CITY.. => 5,
        9 => 4,
        zone => zone % 4,
    }
}

/// Grass grows over trails and slabs.
fn grows_over(above: Option<usize>, below: Option<usize>) -> bool {
    let is_grass = |ground: usize| ground < 4 || ground == 9;
    above.is_some_and(is_grass) && !below.is_none_or(is_grass)
}

/// Wide, soft patches of lighter and darker ground. High ground is nearer to
/// the light.
pub(super) fn light(at: IVec2, height: f32) -> f32 {
    let noise = layered_noise(MAP_SEED ^ 77, at.x as f32 / 9.0, at.y as f32 / 9.0);
    0.86 + 0.2 * noise + 0.04 * height
}
