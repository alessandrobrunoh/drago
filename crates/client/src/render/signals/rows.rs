//! Bars under the feet of the characters.

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

use super::Bar;
use crate::{render::scene::lens::Lens, world::grid::Map};

pub(super) struct Rows<'a> {
    map: &'a Map,
    lens: &'a Lens,
    positions: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl<'a> Rows<'a> {
    pub(super) fn new(map: &'a Map, lens: &'a Lens) -> Self {
        Self {
            map,
            lens,
            positions: Vec::new(),
            colors: Vec::new(),
            indices: Vec::new(),
        }
    }

    /// Under the feet of a character.
    pub(super) fn bar(&mut self, at: Vec2, bar: Bar) {
        let center = self.lens.feet(self.map, at);
        let left = center.x - 18.0;
        let top = center.y - 14.0;
        let sides = [left, left + 36.0];
        let ink = LinearRgba::new(0.012, 0.009, 0.008, 1.0);
        // As the ones over the heads: ink, a thread of bronze, and the hollow. The
        // spells that nobody can stop have a thread of steel.
        let thread = if bar.border == LinearRgba::BLACK {
            LinearRgba::new(0.16, 0.09, 0.04, 1.0)
        } else {
            bar.border
        };
        self.plate(sides, [top, top - 5.0], ink);
        self.plate(sides, [top - 0.4, top - 4.6], thread);
        self.plate(sides, [top - 0.8, top - 4.2], ink);
        let end = left + 36.0 * bar.fraction;
        self.fill([left, end], [top - 1.0, top - 4.0], bar.color);
    }

    /// Pointed at both ends, beyond its sides.
    fn plate(&mut self, [from, to]: [f32; 2], [top, bottom]: [f32; 2], color: LinearRgba) {
        let half = (top - bottom) / 2.0;
        let middle = top - half;
        let corners = [
            (from - half, middle),
            (from, bottom),
            (to, bottom),
            (to + half, middle),
            (to, top),
            (from, top),
        ];
        self.shape(&corners.map(|(x, y)| (x, y, color)));
    }

    /// Lit from above.
    fn fill(&mut self, [from, to]: [f32; 2], [top, bottom]: [f32; 2], color: LinearRgba) {
        if to <= from {
            return;
        }
        let shade = color.with_alpha(0.0) * 0.45 + LinearRgba::BLACK;
        self.shape(&[
            (from, bottom, shade),
            (to, bottom, shade),
            (to, top, color),
            (from, top, color),
        ]);
    }

    /// Corners in order, without hollows.
    fn shape(&mut self, corners: &[(f32, f32, LinearRgba)]) {
        let first = self.positions.len() as u32;
        for &(x, y, color) in corners {
            self.positions.push([x, y, 0.0]);
            self.colors.push(color.to_f32_array());
        }
        for next in 1..corners.len() as u32 - 1 {
            self.indices.extend([first, first + next, first + next + 1]);
        }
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
