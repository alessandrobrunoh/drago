//! Areas on the ground. Hits, previews and warnings all use this file, so what
//! the player sees is what gets hit.

use std::f32::consts::TAU;

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::definition::Shape;

/// A shape placed on the ground.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Area {
    pub shape: Shape,
    /// Center of a circle, tip of a cone or start of a line.
    pub origin: Vec2,
    /// Unit vector towards which cones and lines extend.
    pub direction: Vec2,
}

impl Area {
    /// Whether a character of the given radius touches the area.
    pub fn touches(&self, position: Vec2, radius: f32) -> bool {
        let offset = position - self.origin;
        let distance = offset.length();
        match self.shape {
            Shape::Unit | Shape::Contact => false,
            Shape::Wall { length, width } => {
                let local = Vec2::new(offset.dot(self.direction), offset.perp_dot(self.direction));
                let outside = local.abs() - Vec2::new(width, length) / 2.0;
                outside.max(Vec2::ZERO).length_squared() <= radius * radius
            }
            Shape::Circle { radius: reach } => distance <= reach + radius,
            Shape::Cone { length, angle } => {
                if distance <= radius {
                    return true;
                }
                let away = self.direction.angle_to(offset).abs();
                let margin = (radius / distance).asin();
                distance <= length + radius && away <= angle.to_radians() / 2.0 + margin
            }
            Shape::Line { length, width } | Shape::Path { length, width } => {
                let along = offset.dot(self.direction);
                let aside = offset.perp_dot(self.direction).abs();
                (-radius..=length + radius).contains(&along) && aside <= width / 2.0 + radius
            }
        }
    }

    /// Border of the area, always convex. Empty for a single unit.
    pub fn outline(&self) -> Vec<Vec2> {
        match self.shape {
            Shape::Unit | Shape::Contact => Vec::new(),
            Shape::Wall { length, width } => {
                let side = self.direction.perp() * length / 2.0;
                let front = self.direction * width / 2.0;
                vec![
                    self.origin - front + side,
                    self.origin + front + side,
                    self.origin + front - side,
                    self.origin - front - side,
                ]
            }
            Shape::Circle { radius } => arc(self.origin, radius, 0.0, TAU).collect(),
            Shape::Cone { length, angle } => {
                let half = angle.to_radians() / 2.0;
                let middle = self.direction.to_angle();
                std::iter::once(self.origin)
                    .chain(arc(self.origin, length, middle - half, middle + half))
                    .collect()
            }
            Shape::Line { length, width } | Shape::Path { length, width } => {
                let side = self.direction.perp() * width / 2.0;
                let end = self.origin + self.direction * length;
                vec![
                    self.origin + side,
                    end + side,
                    end - side,
                    self.origin - side,
                ]
            }
        }
    }
}

/// Distance to first contact along a segment, with both radii added together.
pub(super) fn contact(from: Vec2, to: Vec2, center: Vec2, radius: f32) -> Option<f32> {
    let offset = center - from;
    if offset.length_squared() <= radius * radius {
        return Some(0.0);
    }
    let direction = (to - from).try_normalize()?;
    let along = offset.dot(direction);
    let aside = offset.perp_dot(direction);
    let square = radius * radius - aside * aside;
    if along < 0.0 || square < 0.0 {
        return None;
    }
    let entry = (along - square.sqrt()).max(0.0);
    (entry <= from.distance(to)).then_some(entry)
}

fn arc(center: Vec2, radius: f32, from: f32, to: f32) -> impl Iterator<Item = Vec2> {
    let steps = 32;
    (0..=steps).map(move |step| {
        let angle = from + (to - from) * step as f32 / steps as f32;
        center + Vec2::from_angle(angle) * radius
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(shape: Shape) -> Area {
        Area {
            shape,
            origin: Vec2::new(10.0, 10.0),
            direction: Vec2::X,
        }
    }

    #[test]
    fn contact_has_no_area() {
        let contact = area(Shape::Contact);
        assert!(!contact.touches(contact.origin, 1.0));
        assert!(contact.outline().is_empty());
    }

    #[test]
    fn wall_runs_across_the_aim_on_both_sides() {
        let wall = area(Shape::Wall {
            length: 5.0,
            width: 0.6,
        });
        for sign in [-1.0, 1.0] {
            assert!(wall.touches(wall.origin + Vec2::Y * sign * 2.7, 0.3));
            assert!(!wall.touches(wall.origin + Vec2::X * sign * 0.7, 0.3));
        }
        assert_eq!(wall.outline().len(), 4);
        for point in wall.outline() {
            assert!(wall.touches(point, 0.01));
        }
    }

    #[test]
    fn cone_hits_only_in_front() {
        let cone = area(Shape::Cone {
            length: 4.0,
            angle: 60.0,
        });
        assert!(cone.touches(Vec2::new(13.0, 10.0), 0.3));
        assert!(cone.touches(Vec2::new(14.2, 10.0), 0.3));
        assert!(!cone.touches(Vec2::new(14.5, 10.0), 0.3));
        assert!(!cone.touches(Vec2::new(8.0, 10.0), 0.3));
        assert!(!cone.touches(Vec2::new(12.0, 13.0), 0.3));
    }

    #[test]
    fn line_has_a_width() {
        let line = area(Shape::Line {
            length: 6.0,
            width: 1.0,
        });
        assert!(line.touches(Vec2::new(15.0, 10.7), 0.3));
        assert!(!line.touches(Vec2::new(15.0, 10.9), 0.3));
        assert!(!line.touches(Vec2::new(9.0, 10.0), 0.3));
    }

    #[test]
    fn outline_points_lie_on_the_border() {
        for shape in [
            Shape::Circle { radius: 3.0 },
            Shape::Cone {
                length: 5.0,
                angle: 90.0,
            },
            Shape::Line {
                length: 6.0,
                width: 2.0,
            },
        ] {
            let area = area(shape);
            for point in area.outline() {
                assert!(area.touches(point, 0.01));
            }
        }
    }
}
