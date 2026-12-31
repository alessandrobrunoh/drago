//! How the camera of the scene looks at the world, like in the games it takes
//! after: from high above, with what is far a little smaller.
//!
//! Names, bars, numbers and the mouse live in the flat world drawn over the
//! scene, where [`Map::to_screen`] gives everything a place of its own. That
//! place is not where the scene shows it: the [`Lens`] is the only one that
//! knows, both ways.

use std::f32::consts::FRAC_1_SQRT_2;

use bevy::prelude::*;

use super::{
    PIXELS,
    effects::{across, upwards},
    pixels_of_height, stand, step, view_direction,
};
use crate::{
    actors::Position,
    render::{Drawn, Zoom},
    world::{
        grid::Map,
        iso::{STEP_HEIGHT, to_ground},
    },
};

/// Angle between the view and the ground.
pub(super) const PITCH: f32 = 54.0_f32.to_radians();
/// Height of what the camera sees, as an angle. A narrow one, or who is at the
/// bottom would look much larger than who is at the top.
pub(super) const ANGLE: f32 = 30.0_f32.to_radians();
/// Pixels from the feet to the head of a person. What is written higher keeps
/// its distance from there, however far it is: two lines never touch.
const HEAD: f32 = 44.0;
/// Part of the distance of the camera before which nothing has a place.
const TOO_NEAR: f32 = 0.05;
/// Tiles from the middle at which nothing is on the screen.
const AWAY: f32 = 60.0;

/// What the camera sees in this frame.
#[derive(Resource, Clone, Copy, Debug)]
pub struct Lens {
    /// Middle of the flat world on the screen.
    center: Vec2,
    /// What the scene has there.
    target: Vec3,
    /// Metres from the camera to it. At this distance everything is as large as
    /// in the flat world.
    distance: f32,
    /// Half of the flat world on the screen.
    half: Vec2,
}

impl Default for Lens {
    fn default() -> Self {
        Self::aimed(Vec2::ZERO, 0.0, Vec2::new(854.0, 480.0))
    }
}

impl Lens {
    /// The lens that shows an area of the flat world around a point, whose
    /// ground is that many steps high.
    pub fn aimed(center: Vec2, height: f32, area: Vec2) -> Self {
        let ground = to_ground(center - Vec2::Y * height * STEP_HEIGHT);
        Self {
            center,
            target: Vec3::new(ground.x, height * step(), ground.y),
            distance: area.y / PIXELS / 2.0 / (ANGLE / 2.0).tan(),
            half: area / 2.0,
        }
    }

    pub fn target(&self) -> Vec3 {
        self.target
    }

    pub fn distance(&self) -> f32 {
        self.distance
    }

    pub fn eye(&self) -> Vec3 {
        self.target - view_direction() * self.distance
    }

    /// How large something looks at a point, or nothing behind the camera.
    pub fn scale(&self, at: Vec3) -> Option<f32> {
        let depth = (at - self.target).dot(view_direction()) + self.distance;
        (depth > self.distance * TOO_NEAR).then(|| self.distance / depth)
    }

    /// Where the flat world has to draw what lies over a point of the scene.
    pub fn place(&self, at: Vec3) -> Option<Vec2> {
        let scale = self.scale(at)?;
        let away = at - self.target;
        let seen = Vec2::new(away.dot(across()), away.dot(upwards()));
        Some(self.center + seen * PIXELS * scale)
    }

    /// Where the scene shows a position of the ground. Behind the camera it is
    /// where the flat world has it: far below the screen.
    pub fn feet(&self, map: &Map, ground: Vec2) -> Vec2 {
        self.place(stand(map, ground))
            .unwrap_or_else(|| map.to_screen(ground))
    }

    /// Place of something written over a position, given its distance in pixels
    /// from the feet.
    pub fn label(&self, map: &Map, ground: Vec2, offset: Vec2) -> Vec2 {
        let tall = offset.y.clamp(0.0, HEAD);
        let head = stand(map, ground) + Vec3::Y * tall / pixels_of_height();
        self.place(head).map_or_else(
            || map.to_screen(ground) + offset,
            |head| head + Vec2::new(offset.x, offset.y - tall),
        )
    }

    /// The space on the screen of what stands at a point of the scene.
    pub fn upright(&self, at: Vec3, half: f32, tall: f32) -> Option<Rect> {
        let wide = Vec2::X * half * PIXELS * self.scale(at)?;
        let feet = self.place(at)?;
        let head = self.place(at + Vec3::Y * tall)?;
        Some(Rect::from_corners(feet - wide, head + wide))
    }

    /// The space on the screen of a picture that stands on the ground, given
    /// with its pixels around the feet.
    pub fn body(&self, map: &Map, ground: Vec2, around: Rect) -> Rect {
        let at = stand(map, ground);
        let edges = || {
            let scale = self.scale(at)?;
            let feet = self.place(at)?;
            let edge = |x: f32, y: f32| {
                let high = self.place(at + Vec3::Y * y.max(0.0) / pixels_of_height())?;
                Some(Vec2::new(feet.x + x * scale, high.y + y.min(0.0) * scale))
            };
            Some(Rect::from_corners(
                edge(around.min.x, around.min.y)?,
                edge(around.max.x, around.max.y)?,
            ))
        };
        edges().unwrap_or_else(|| {
            let feet = map.to_screen(ground);
            Rect::from_corners(feet + around.min, feet + around.max)
        })
    }

    /// The position of the ground seen at a point of the flat world: the nearest
    /// to who looks.
    pub fn ground(&self, map: &Map, seen: Vec2) -> Vec2 {
        let eye = self.eye();
        let off = (seen - self.center) / PIXELS;
        let ray = view_direction() * self.distance + across() * off.x + upwards() * off.y;
        // Always downwards: the view is much steeper than it is wide.
        let fall = ray.y.min(-0.01);
        map.seen(|height| (eye + ray * ((height * step() - eye.y) / fall)).xz())
    }

    /// Whether something of this size, in metres, can be on the screen.
    pub fn sees(&self, at: Vec3, reach: f32) -> bool {
        let (Some(scale), Some(place)) = (self.scale(at), self.place(at)) else {
            return false;
        };
        let out = (place - self.center).abs() - self.half;
        out.max_element() < reach * PIXELS * scale
    }

    /// Whether high ground is between the camera and a point.
    pub fn is_hidden(&self, map: &Map, at: Vec3) -> bool {
        const PART: f32 = 0.25;
        let back = (self.eye() - at).normalize_or(Vec3::Y);
        // Up to over the highest ground.
        (1..=16).any(|part| {
            let point = at + back * PART * part as f32;
            map.height(point.xz()) * step() > point.y
        })
    }
}

/// From the camera into the scene.
pub(super) fn way() -> Vec3 {
    let (sine, cosine) = PITCH.sin_cos();
    Vec3::new(-cosine * FRAC_1_SQRT_2, -sine, -cosine * FRAC_1_SQRT_2)
}

/// Position of the ground under something of the flat world that has neither a
/// [`Position`] nor a [`Drawn`], so that it is drawn where the scene shows it.
#[derive(Component, Clone, Copy, Debug)]
pub struct Foot(pub Vec2);

type Root = (
    Entity,
    &'static Transform,
    Option<&'static Foot>,
    Option<&'static Drawn>,
    Option<&'static Position>,
    &'static InheritedVisibility,
);
type OnGround = (
    Without<ChildOf>,
    Or<(With<Foot>, With<Drawn>, With<Position>)>,
);

/// Brings what stands on the ground of the flat world where the scene shows it.
/// Each piece moves as a whole and keeps its size, so what is written is always
/// as easy to read. The transforms stay those of the flat world: only the last
/// step before drawing changes.
pub(in crate::render) fn bend(
    lens: Res<Lens>,
    map: Res<Map>,
    zoom: Res<Zoom>,
    roots: Query<Root, OnGround>,
    families: Query<&Children>,
    mut parts: Query<(&Transform, &InheritedVisibility, &mut GlobalTransform)>,
) {
    for (entity, place, foot, drawn, position, is_visible) in &roots {
        let ground = (foot.map(|it| it.0))
            .or(drawn.map(|it| it.0))
            .or(position.map(|it| it.0));
        let Some(ground) = ground.filter(|it| it.distance(lens.target.xz()) < AWAY) else {
            continue;
        };
        let feet = map.to_screen(ground);
        let shift = |from: Vec3| {
            let from = from.truncate();
            zoom.fit(lens.label(&map, ground, from - feet)) - from
        };
        let root = GlobalTransform::from(*place);
        if is_visible.get()
            && let Ok((.., mut global)) = parts.get_mut(entity)
        {
            global.set_if_neq(moved(root, shift(root.translation())));
        }
        // A child can be visible by itself when its root is not.
        for &child in families.get(entity).into_iter().flatten() {
            let Ok((place, ..)) = parts.get(child) else {
                continue;
            };
            let flat = root.mul_transform(*place);
            carry(
                child,
                flat,
                shift(flat.translation()),
                &families,
                &mut parts,
            );
        }
    }
}

fn moved(flat: GlobalTransform, shift: Vec2) -> GlobalTransform {
    let mut affine = flat.affine();
    affine.translation += Vec3A::from(shift.extend(0.0));
    affine.into()
}

/// Moves a piece with all that hangs from it.
fn carry(
    entity: Entity,
    flat: GlobalTransform,
    shift: Vec2,
    families: &Query<&Children>,
    parts: &mut Query<(&Transform, &InheritedVisibility, &mut GlobalTransform)>,
) {
    if let Ok((_, is_visible, mut global)) = parts.get_mut(entity)
        && is_visible.get()
    {
        global.set_if_neq(moved(flat, shift));
    }
    for &child in families.get(entity).into_iter().flatten() {
        let Ok((place, ..)) = parts.get(child) else {
            continue;
        };
        let flat = flat.mul_transform(*place);
        carry(child, flat, shift, families, parts);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{
        grid::{Arena, tile_center},
        iso,
    };

    fn map() -> Map {
        let arena = Arena {
            center: Vec2::splat(300.5),
            radius: 14.0,
            chest: Vec2::splat(310.5),
            exits: [Vec2::splat(285.5); 2],
        };
        Map::open(Vec2::splat(50.5), arena)
    }

    fn over(ground: Vec2) -> Lens {
        Lens::aimed(iso::to_screen(ground), 0.0, Vec2::new(854.0, 480.0))
    }

    #[test]
    fn the_middle_of_the_screen_is_as_in_the_flat_world() {
        let (map, at) = (map(), Vec2::new(60.0, 40.0));
        let lens = over(at);
        assert!(lens.feet(&map, at).distance(iso::to_screen(at)) < 1e-2);
        assert!((lens.scale(lens.target()).unwrap() - 1.0).abs() < 1e-4);
        let aside = lens.place(lens.target() + across()).unwrap();
        assert!((aside.x - lens.center.x - PIXELS).abs() < 1e-2);
    }

    #[test]
    fn what_is_far_looks_smaller_but_not_too_much() {
        let lens = over(Vec2::splat(60.0));
        let far = lens
            .scale(lens.target() - Vec3::new(5.0, 0.0, 5.0))
            .unwrap();
        let near = lens
            .scale(lens.target() + Vec3::new(5.0, 0.0, 5.0))
            .unwrap();
        assert!((0.75..0.95).contains(&far), "{far}");
        assert!((1.05..1.3).contains(&near), "{near}");
    }

    #[test]
    fn the_mouse_finds_the_ground_it_points_at() {
        let map = map();
        let lens = over(Vec2::splat(60.0));
        for away in [
            Vec2::ZERO,
            Vec2::new(7.0, -7.0),
            Vec2::new(-6.0, -5.0),
            Vec2::new(4.0, 5.0),
        ] {
            let at = Vec2::splat(60.0) + away;
            let found = lens.ground(&map, lens.feet(&map, at));
            assert!(found.distance(at) < 1e-2, "{found} is not {at}");
        }
    }

    #[test]
    fn high_ground_hides_what_is_behind_it() {
        let mut map = map();
        for y in 62..70 {
            for x in 62..70 {
                map.tile_mut(IVec2::new(x, y)).unwrap().set_height(4);
            }
        }
        map.round_edges();
        let lens = over(Vec2::splat(60.0));
        let behind = stand(&map, tile_center(IVec2::splat(61)));
        assert!(lens.is_hidden(&map, behind));
        assert!(!lens.is_hidden(&map, stand(&map, Vec2::splat(55.5))));
        // The mouse finds the top, not what it hides.
        let top = Vec2::splat(64.5);
        let found = lens.ground(&map, lens.feet(&map, top));
        assert!(found.distance(top) < 0.2, "{found}");
    }

    #[test]
    fn lines_over_a_head_keep_their_distance() {
        let map = map();
        let lens = over(Vec2::splat(60.0));
        let far = Vec2::splat(54.0);
        let line = |rise: f32| lens.label(&map, far, Vec2::Y * rise).y;
        assert!((line(60.0) - line(50.0) - 10.0).abs() < 1e-2);
        // They start from the head that the scene shows.
        let head = stand(&map, far) + Vec3::Y * HEAD / pixels_of_height();
        assert_eq!(line(HEAD), lens.place(head).unwrap().y);
    }

    #[test]
    fn what_is_behind_the_camera_has_no_place() {
        let lens = over(Vec2::splat(60.0));
        assert!(
            lens.place(lens.target() + Vec3::new(60.0, 0.0, 60.0))
                .is_none()
        );
        assert!(!lens.sees(lens.target() + Vec3::new(60.0, 0.0, 60.0), 5.0));
        assert!(lens.sees(lens.target(), 0.1));
    }
}
