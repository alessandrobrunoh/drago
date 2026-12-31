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
        let end = left + (36.0 * bar.fraction).round();
        self.block([left - 1.0, left + 37.0], [top, top - 5.0], bar.border);
        let inside = [top - 1.0, top - 4.0];
        self.block(
            [left, left + 36.0],
            inside,
            LinearRgba::new(0.02, 0.02, 0.03, 1.0),
        );
        self.block([left, end], inside, bar.color);
    }

    fn block(&mut self, [from, to]: [f32; 2], [top, bottom]: [f32; 2], color: LinearRgba) {
        if to <= from {
            return;
        }
        let first = self.positions.len() as u32;
        let corners = [(from, top), (to, top), (to, bottom), (from, bottom)];
        self.positions.extend(corners.map(|(x, y)| [x, y, 0.0]));
        self.colors.extend([color.to_f32_array(); 4]);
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
