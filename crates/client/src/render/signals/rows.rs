//! Cuts the areas into rows of art pixels, so that they look drawn by hand.

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

use super::{Bar, Signal};
use crate::{
    combat::{definition::Shape, shapes::Area},
    world::{
        grid::{Map, tile_of},
        iso::{STEP_HEIGHT, TILE_WIDTH, to_ground, to_screen},
    },
};

/// Shapes drawn as rows of whole art pixels, like the rest of the picture. They
/// are cut on the flat ground, then lifted to where the ground really is.
pub(super) struct Rows<'a> {
    map: &'a Map,
    /// Pixels to go up, when the whole area is at the same height.
    lift: Option<f32>,
    positions: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl<'a> Rows<'a> {
    pub(super) fn new(map: &'a Map) -> Self {
        Self {
            map,
            lift: None,
            positions: Vec::new(),
            colors: Vec::new(),
            indices: Vec::new(),
        }
    }

    /// Under the feet of a character. It never bends with the ground.
    pub(super) fn bar(&mut self, at: Vec2, bar: Bar) {
        self.lift = Some(self.map.height(at) * STEP_HEIGHT);
        let center = to_screen(at).round();
        let left = center.x - 18.0;
        let top = center.y - 14.0;
        let end = left + (36.0 * bar.fraction).round();
        for row in 0..5 {
            let y = top - row as f32;
            self.block(left - 1.0, left + 37.0, y, bar.border.to_f32_array());
            if (1..4).contains(&row) {
                self.block(left, left + 36.0, y, [0.02, 0.02, 0.03, 1.0]);
                self.block(left, end, y, bar.color.to_f32_array());
            }
        }
    }

    pub(super) fn push(&mut self, signal: &Signal) {
        let origin = signal.area.origin;
        let points = signal.area.outline();
        let far = points.iter().map(|point| point.distance(origin));
        // High ground also covers the tile behind it, and bends the edges of the
        // next one.
        let reach = far.fold(0.0, f32::max).ceil() as i32 + 2;
        let is_level = self.map.is_level(origin, reach);
        self.lift = is_level.then(|| self.map.height(origin) * STEP_HEIGHT);

        let inside_color = signal.inside.unwrap_or(signal.color);
        let (top, spans) = spans(&signal.area);
        for (index, &(from, to)) in spans.iter().enumerate() {
            let y = top - index as f32;
            let color = |alpha: f32| signal.color.with_alpha(alpha).to_f32_array();
            let fill = inside_color.with_alpha(signal.fill).to_f32_array();
            // Inside is what also belongs to the rows above and below.
            let near = |shift: isize| {
                index
                    .checked_add_signed(shift)
                    .and_then(|index| spans.get(index))
            };
            let inside = match (near(-1), near(1)) {
                (Some(above), Some(below)) => {
                    let start = from.max(above.0).max(below.0) + 1.0;
                    let end = to.min(above.1).min(below.1) - 1.0;
                    (start < end).then_some((start, end))
                }
                _ => None,
            };
            let border = color(signal.border);
            match inside {
                Some((start, end)) => {
                    self.block(from, start, y, border);
                    self.block(start, end, y, fill);
                    self.block(end, to, y, border);
                }
                None => self.block(from, to, y, border),
            }
        }
        if signal.progress > 0.02 {
            let (top, spans) = self::spans(&grown(signal.area, signal.progress));
            let color = inside_color.with_alpha(0.28).to_f32_array();
            for (index, &(from, to)) in spans.iter().enumerate() {
                self.block(from, to, top - index as f32, color);
            }
        }
    }

    fn block(&mut self, from: f32, to: f32, top: f32, color: [f32; 4]) {
        // The inside of a large circle without a color would be a lot of work.
        if to <= from || color[3] == 0.0 {
            return;
        }
        if let Some(lift) = self.lift {
            self.quad([from, to], top, |_| lift, color);
            return;
        }
        // One piece for each tile, because each one can have its own height.
        let mut start = from;
        while start < to {
            let inside = to_ground(Vec2::new(start + 0.5, top - 0.5));
            let corner = inside.floor();
            let left = Vec2::new(1.0 - (inside.x - corner.x), inside.y - corner.y);
            let end = (start + (left.min_element() * TILE_WIDTH).ceil().max(1.0)).min(to);
            start = self.piece([start, end], top, color);
        }
    }

    /// Draws a row from its start for as long as the ground does not jump, and
    /// returns where it stops. The whole row must be on one tile.
    fn piece(&mut self, [start, end]: [f32; 2], top: f32, color: [f32; 4]) -> f32 {
        /// The edge of a floor could enter and leave a longer piece unseen.
        const LONGEST: f32 = 6.0;
        let map = self.map;
        let ground = |x: f32| to_ground(Vec2::new(x + 0.5, top - 0.5));
        let inside = ground(start);
        let tile = map.tile_at(inside).unwrap_or_default();
        if tile.stairs().is_some() {
            if !map.is_covered(inside) {
                let corner = inside.floor();
                let lift = |at| tile.height_at(to_ground(at) - corner) * STEP_HEIGHT;
                self.quad([start, end], top, lift, color);
            }
            return end;
        }
        let look = |x: f32| (map.height(ground(x)), map.is_covered(ground(x)));
        let mut end = end;
        let mut seen = (f32::from(tile.height()), false);
        if !map.is_flat(tile_of(inside)) {
            seen = look(start);
            end = end.min(start + LONGEST);
            while end - start > 1.0 && look(end - 1.0) != seen {
                end = start + ((end - start) / 2.0).ceil().min(end - start - 1.0);
            }
        }
        let (height, is_covered) = seen;
        if !is_covered {
            self.quad([start, end], top, |_| height * STEP_HEIGHT, color);
        }
        end
    }

    /// Part of a row, with each corner lifted by the ground under it.
    fn quad(
        &mut self,
        [from, to]: [f32; 2],
        top: f32,
        lift: impl Fn(Vec2) -> f32,
        color: [f32; 4],
    ) {
        let first = self.positions.len() as u32;
        let corners = [(from, top), (to, top), (to, top - 1.0), (from, top - 1.0)];
        self.positions
            .extend(corners.map(|(x, y)| [x, y + lift(Vec2::new(x, y)), 0.0]));
        self.colors.extend([color; 4]);
        self.indices
            .extend([0, 3, 2, 0, 2, 1].map(|corner| first + corner));
    }

    pub(super) fn into_mesh(mut self) -> Mesh {
        if self.positions.is_empty() {
            // An empty mesh cannot be sent to the graphics card.
            self.positions.extend([[0.0; 3]; 3]);
            self.colors.extend([[0.0; 4]; 3]);
            self.indices.extend([0, 1, 2]);
        }
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        .with_inserted_indices(Indices::U32(self.indices))
    }
}

/// The same area at a part of its size.
fn grown(area: Area, part: f32) -> Area {
    let shape = match area.shape {
        Shape::Unit | Shape::Contact => area.shape,
        Shape::Wall { length, width } => Shape::Wall {
            length: length * part,
            width,
        },
        Shape::Circle { radius } => Shape::Circle {
            radius: radius * part,
        },
        Shape::Cone { length, angle } => Shape::Cone {
            length: length * part,
            angle,
        },
        Shape::Path { length, width } => Shape::Path {
            length: length * part,
            width,
        },
        Shape::Line { length, width } => Shape::Line {
            length: length * part,
            width,
        },
    };
    Area { shape, ..area }
}

/// First row and horizontal extent of every row of an area on the screen.
/// It relies on the outline being convex.
pub(super) fn spans(area: &Area) -> (f32, Vec<(f32, f32)>) {
    let points: Vec<Vec2> = area.outline().into_iter().map(to_screen).collect();
    let Some(first) = points.first() else {
        return (0.0, Vec::new());
    };
    let (low, high) = points
        .iter()
        .fold((first.y, first.y), |(low, high), point| {
            (low.min(point.y), high.max(point.y))
        });
    let (top, bottom) = (high.round(), low.round());
    let rows = (0..(top - bottom) as usize)
        .map(|row| {
            let y = top - row as f32 - 0.5;
            let mut span = (f32::MAX, f32::MIN);
            for (index, a) in points.iter().enumerate() {
                let b = &points[(index + 1) % points.len()];
                if (a.y <= y) != (b.y <= y) {
                    let x = a.x + (b.x - a.x) * (y - a.y) / (b.y - a.y);
                    span = (span.0.min(x), span.1.max(x));
                }
            }
            if span.0 > span.1 {
                (0.0, 0.0)
            } else {
                (span.0.round(), span.1.round())
            }
        })
        .collect();
    (top, rows)
}
