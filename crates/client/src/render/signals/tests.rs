use bevy::prelude::*;

use super::{rows::spans, warnings::circle};
use crate::combat::{definition::Shape, shapes::Area};

#[test]
fn a_circle_on_the_ground_is_twice_as_wide_as_tall() {
    let (_, rows) = spans(&circle(Vec2::splat(20.0), 3.0));
    let width = rows.iter().map(|(from, to)| to - from).fold(0.0, f32::max);
    let ratio = width / rows.len() as f32;
    assert!((ratio - 2.0).abs() < 0.05, "{ratio}");
}

#[test]
fn rows_match_the_area_that_hits() {
    let area = Area {
        shape: Shape::Cone {
            length: 6.0,
            angle: 60.0,
        },
        origin: Vec2::splat(20.0),
        direction: Vec2::X,
    };
    let (top, rows) = spans(&area);
    for (index, (from, to)) in rows.into_iter().enumerate() {
        if to - from < 4.0 {
            continue;
        }
        let y = top - index as f32 - 0.5;
        let middle = crate::world::iso::to_ground(Vec2::new((from + to) / 2.0, y));
        assert!(area.touches(middle, 0.05));
    }
}
