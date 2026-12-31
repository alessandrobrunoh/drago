//! How close the camera looks. It fits the window, and the wheel changes it.

use bevy::{prelude::*, window::PrimaryWindow};

use crate::settings::Settings;

/// Rows of art pixels that must fit in the window, at most, before the wheel is used.
const VIEW_HEIGHT: f32 = 360.0;
/// Art pixels that the wheel can show at most: enemies do not exist much farther.
const FARTHEST: Vec2 = Vec2::new(820.0, 460.0);
/// Rows of art pixels left when the camera is as close as it can be.
const CLOSEST: f32 = 120.0;
/// How fast the camera reaches the new distance: higher is stiffer.
const PULL: f32 = 18.0;
/// Keep text at native size from 720p through 1080p. Larger screens follow
/// the design canvas; smaller ones must still fit the largest windows.
fn interface_scale(size: Vec2) -> f32 {
    let fit = |canvas: Vec2| (size / canvas).min_element();
    fit(Vec2::new(1920., 1080.))
        .max(1.)
        .min(fit(Vec2::new(1280., 720.)))
}

/// Art pixels that the wheel can show at most, in place of the usual limit. Only
/// for who watches without playing, like the example of the big battles.
#[derive(Resource, Clone, Copy, Debug)]
pub struct Reach(pub Vec2);

/// Relation between art pixels and window.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct Zoom {
    /// Screen pixels for each art pixel, always a whole number so that they
    /// all have the same size.
    pub pixels: f32,
    /// World units for each logical pixel of the window.
    pub scale: f32,
}

impl Default for Zoom {
    fn default() -> Self {
        Self {
            pixels: 1.0,
            scale: 1.0,
        }
    }
}

impl Zoom {
    /// Moves a point to the nearest screen pixel. What moves uses it instead of
    /// [`snapped`](super::snapped): steps of a whole art pixel would look jerky.
    pub fn fit(&self, at: Vec2) -> Vec2 {
        (at * self.pixels).round() / self.pixels
    }
}

/// How much the player brought the camera closer, in screen pixels for each art
/// pixel. Below zero it is farther than usual.
#[derive(Resource, Default, Debug)]
pub struct Closeness(f32);

/// Seconds of rest of the wheel before its choice is saved: not at every notch.
const REST: f32 = 1.0;

/// Starts from the distance of the last game.
pub(super) fn recall(settings: Res<Settings>, mut closeness: ResMut<Closeness>) {
    closeness.0 = settings.zoom as f32;
}

pub(super) fn remember(
    time: Res<Time<Real>>,
    closeness: Res<Closeness>,
    mut settings: ResMut<Settings>,
    mut last: Local<Option<f32>>,
    mut rest: Local<Option<f32>>,
) {
    // Compared, because fitting the window touches it in every frame.
    let is_turned = last
        .replace(closeness.0)
        .is_some_and(|it| it != closeness.0);
    if is_turned {
        *rest = Some(0.0);
    }
    let Some(waited) = &mut *rest else {
        return;
    };
    *waited += time.delta_secs();
    if *waited >= REST {
        *rest = None;
        let zoom = closeness.0.round() as i32;
        if settings.zoom != zoom {
            settings.zoom = zoom;
        }
    }
}

impl Closeness {
    pub fn add(&mut self, steps: f32) {
        self.0 += steps;
    }

    /// Whether more world than usual is on the screen.
    pub fn is_far(&self) -> bool {
        self.0.round() < 0.0
    }

    /// [`Self::pixels_within`] the usual limit.
    #[cfg(test)]
    fn pixels(&mut self, window: Vec2, usual: f32) -> f32 {
        self.pixels_within(FARTHEST, window, usual)
    }

    /// Screen pixels for each art pixel, starting from the usual ones. What goes
    /// over the limits, `reach` for the farthest, is forgotten, so that turning
    /// back answers at once.
    fn pixels_within(&mut self, reach: Vec2, window: Vec2, usual: f32) -> f32 {
        let farthest = (window / reach).max_element().ceil().min(usual);
        let closest = (window.y / CLOSEST).ceil().max(usual);
        self.0 = self.0.clamp(farthest - usual, closest - usual);
        usual + self.0.round()
    }
}

/// The largest whole zoom that shows no more than [`VIEW_HEIGHT`] rows.
fn usual_pixels(window: Vec2) -> f32 {
    (window.y / VIEW_HEIGHT).ceil().max(1.0)
}

pub(super) fn fit_window(
    // The game can be stopped behind the settings.
    time: Res<Time<Real>>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut closeness: ResMut<Closeness>,
    mut zoom: ResMut<Zoom>,
    mut projection: Single<&mut Projection, With<Camera2d>>,
    mut ui_scale: ResMut<UiScale>,
    reach: Option<Res<Reach>>,
) {
    let size = window.physical_size().as_vec2();
    // As it is while the window is minimized.
    if size.min_element() < 1.0 {
        return;
    }
    let usual = usual_pixels(size);
    let reach = reach.map_or(FARTHEST, |reach| reach.0);
    let pixels = closeness.pixels_within(reach, size, usual);
    let wanted = Zoom {
        pixels,
        scale: window.scale_factor() / pixels,
    };
    zoom.set_if_neq(wanted);

    // The interface follows the window, never the wheel.
    let interface = interface_scale(size) / window.scale_factor();
    let is_new_window = ui_scale.0 != interface;
    if is_new_window {
        ui_scale.0 = interface;
    }
    let Projection::Orthographic(current) = &**projection else {
        return;
    };
    let away = wanted.scale - current.scale;
    if away == 0.0 {
        return;
    }
    let is_close = away.abs() < wanted.scale * 0.004;
    let next = if is_new_window || is_close {
        wanted.scale
    } else {
        current.scale + away * (1.0 - (-PULL * time.delta_secs()).exp())
    };
    if let Projection::Orthographic(current) = &mut **projection {
        current.scale = next;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interface_fits_without_a_jump_above_1080p() {
        assert_eq!(interface_scale(Vec2::new(1280., 720.)), 1.);
        assert_eq!(interface_scale(Vec2::new(1920., 1080.)), 1.);
        assert_eq!(interface_scale(Vec2::new(3840., 2160.)), 2.);
        assert_eq!(interface_scale(Vec2::new(960., 720.)), 0.75);
    }

    #[test]
    fn moving_things_stay_on_screen_pixels() {
        let zoom = Zoom {
            pixels: 4.0,
            scale: 0.25,
        };
        assert_eq!(zoom.fit(Vec2::new(10.3, -2.1)), Vec2::new(10.25, -2.0));
    }

    #[test]
    fn the_wheel_stops_at_both_ends_and_answers_at_once_when_it_turns_back() {
        let window = Vec2::new(2560.0, 1440.0);
        let usual = usual_pixels(window);
        let mut closeness = Closeness::default();
        assert_eq!(closeness.pixels(window, usual), 6.0);
        assert!(!closeness.is_far());

        closeness.add(-100.0);
        assert_eq!(closeness.pixels(window, usual), 4.0);
        assert!(closeness.is_far());
        closeness.add(1.0);
        assert_eq!(closeness.pixels(window, usual), 5.0);
        closeness.add(100.0);
        assert_eq!(closeness.pixels(window, usual), 12.0);
        closeness.add(-1.0);
        assert_eq!(closeness.pixels(window, usual), 11.0);
    }

    #[test]
    fn every_window_can_look_closer_and_never_past_the_world() {
        for (x, y) in [
            (640, 360),
            (1280, 720),
            (1920, 1080),
            (3024, 1890),
            (3440, 1440),
            (5120, 1440),
        ] {
            let window = UVec2::new(x, y).as_vec2();
            let usual = usual_pixels(window);
            let mut closeness = Closeness(-100.0);
            let farthest = closeness.pixels(window, usual);
            assert!(farthest >= 1.0);
            assert!(farthest == usual || (window / farthest).cmple(FARTHEST).all());
            closeness.add(100.0);
            assert!(closeness.pixels(window, usual) > usual);
        }
    }
}
