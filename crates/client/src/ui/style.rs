//! The shapes of the interface: dark iron with borders of bronze. What a node is
//! made of is in [`super::skin`]; here are the colours under it and the corners.
//! Changing theme never changes layout, focus, scroll position or the entities
//! handling pointer input.
use std::f32::consts::TAU;

use bevy::prelude::*;

use super::{INK, Paint, SLOT, skin::Skin};
use crate::{
    render::atlas::Atlas,
    settings::{Settings, Theme},
};

/// Corners of a whole window and of all the rest. The metal over them is cut
/// straight: they are as round as they can be without coming out of it.
const WINDOW: BorderRadius = BorderRadius::px(22.0, 22.0, 22.0, 22.0);
pub(super) const ROUND: BorderRadius = BorderRadius::px(7.0, 7.0, 7.0, 7.0);
/// For what lies inside something else, a few pixels from its border.
pub(super) const INNER: BorderRadius = BorderRadius::px(3.0, 3.0, 3.0, 3.0);

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Surface {
    /// A window.
    Frame,
    /// A box or a slot. It keeps the colour it is given.
    Trim,
    /// The page of a window, that stands alone.
    Paper,
    /// The band of a title, and what is chosen.
    Ribbon,
    /// Something to click. It keeps the colour it is given.
    Button,
}

impl Surface {
    fn corners(self) -> BorderRadius {
        match self {
            Self::Frame | Self::Paper => WINDOW,
            Self::Trim | Self::Ribbon | Self::Button => ROUND,
        }
    }

    pub(super) fn skin(self, is_button: bool) -> Skin {
        match self {
            Self::Frame | Self::Paper => Skin::Window,
            Self::Trim => Skin::Well,
            Self::Ribbon if is_button => Skin::Chosen,
            Self::Ribbon => Skin::Title,
            Self::Button => Skin::Raised,
        }
    }

    /// Only for windows, to lift them off the world.
    pub(super) fn shadow(self) -> BoxShadow {
        if !matches!(self, Self::Frame | Self::Paper) {
            return BoxShadow(Vec::new());
        }
        BoxShadow::new(
            Color::srgba(0.03, 0.01, 0.01, 0.6),
            px(0),
            px(8),
            px(0),
            px(22),
        )
    }
}

pub(super) fn heading(atlas: &Atlas, text: impl Into<String>) -> impl Bundle {
    (
        Node {
            padding: UiRect::axes(px(14), px(6)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            flex_shrink: 0.,
            ..default()
        },
        Surface::Ribbon,
        Pickable::IGNORE,
        children![super::label(atlas, text, 28., super::GOLD)],
    )
}

/// Words of a page, without a shadow.
pub(super) fn paper_text(atlas: &Atlas, text: impl Into<String>, size: f32) -> impl Bundle {
    words(atlas, text, size, super::TEXT)
}

/// Words of a page that matter less.
pub(super) fn paper_muted(atlas: &Atlas, text: impl Into<String>, size: f32) -> impl Bundle {
    words(atlas, text, size, super::MUTED)
}

pub(super) fn words(
    atlas: &Atlas,
    text: impl Into<String>,
    size: f32,
    color: Color,
) -> impl Bundle {
    (
        Text::new(text),
        atlas.interface_font(size),
        TextColor(color),
        Pickable::IGNORE,
    )
}

/// Good and bad news, in words.
pub(super) const BETTER: Color = super::TAB_COLORS[4];
pub(super) const WORSE: Color = super::TAB_COLORS[1];

/// The iron of a window, under its [`super::skin::Skin`]: lighter on top.
fn iron(theme: Theme) -> [Color; 2] {
    match theme {
        Theme::Leather => [Color::srgb_u8(52, 45, 43), Color::srgb_u8(25, 21, 22)],
        Theme::Iron => [Color::srgb_u8(48, 51, 58), Color::srgb_u8(20, 22, 27)],
    }
}

type Shapes = (
    Ref<'static, Surface>,
    &'static mut BackgroundColor,
    Option<&'static mut BackgroundGradient>,
    Has<Paint>,
);

pub(super) fn apply(
    settings: Res<Settings>,
    mut last: Local<Option<Theme>>,
    mut surfaces: Query<Shapes>,
) {
    let theme = settings.theme;
    let changed = last.replace(theme) != Some(theme);
    for (surface, mut background, gradient, is_button) in &mut surfaces {
        if !changed && !surface.is_changed() {
            continue;
        }
        let [top, bottom] = iron(theme);
        match *surface {
            Surface::Frame | Surface::Paper => {
                background.0 = bottom;
                if let Some(mut gradient) = gradient {
                    let stops = vec![ColorStop::auto(top), ColorStop::auto(bottom)];
                    gradient.0 = vec![LinearGradient::to_bottom(stops).into()];
                }
            }
            // One can see a little through its metal.
            Surface::Ribbon if !is_button => background.0 = INK,
            Surface::Ribbon | Surface::Trim => {}
            Surface::Button => {
                if background.0.is_fully_transparent() {
                    background.0 = SLOT;
                }
            }
        }
    }
}

type Reshaped = Or<(Changed<Node>, Changed<Surface>, Added<Paint>)>;

/// Rounds, once, the corners of surfaces, buttons and boxes with a border. A
/// node with corners of its own keeps them.
pub(super) fn round_corners(mut nodes: Query<(&mut Node, Option<&Surface>, Has<Paint>), Reshaped>) {
    for (mut node, surface, is_button) in &mut nodes {
        if node.border_radius != BorderRadius::ZERO {
            continue;
        }
        let is_box = node.border.left != Val::ZERO && node.border.top != Val::ZERO;
        let is_screen = node.width == percent(100) && node.height == percent(100);
        let corners = match surface {
            Some(surface) => surface.corners(),
            None if (is_button || is_box) && !is_screen => ROUND,
            None => continue,
        };
        node.border_radius = corners;
    }
}

/// Thickness of [`rim`].
pub(super) const RIM: f32 = 8.0;

/// The metal border of a map, over its square corners. `outside` is how far it
/// goes out of the node it is in.
pub(super) fn rim(outside: f32) -> impl Bundle {
    (around(outside), Skin::Map, Pickable::IGNORE)
}

/// The pointed metal around what fills a bar: first child of a node as large as
/// that.
pub(super) fn bar_frame() -> impl Bundle {
    let node = Node {
        top: px(-3),
        bottom: px(-3),
        ..around(5.0)
    };
    (node, Skin::Track, Pickable::IGNORE)
}

/// As large as its parent, and `outside` more at each side.
pub(super) fn around(outside: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(-outside),
        right: px(-outside),
        top: px(-outside),
        bottom: px(-outside),
        ..default()
    }
}

/// Steps in a whole turn of a clock: in between nothing has to be drawn again.
const CLOCK_STEPS: f32 = 120.0;

/// A dark slice over a picture with these corners, closing like the hand of a
/// clock. It starts empty: see [`set_clock`].
pub(super) fn clock(corners: BorderRadius) -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            top: px(0),
            width: percent(100),
            height: percent(100),
            border_radius: corners,
            ..default()
        },
        BackgroundGradient::default(),
        Pickable::IGNORE,
    )
}

fn whole_steps(share: f32) -> f32 {
    (share.clamp(0.0, 1.0) * CLOCK_STEPS).ceil() / CLOCK_STEPS
}

/// A turn, clockwise from the top, with one colour up to an angle and another
/// from there on.
fn turn(first: Color, angle: f32, second: Color) -> Vec<Gradient> {
    let stops = vec![
        AngularColorStop::new(first, 0.0),
        AngularColorStop::new(first, angle),
        AngularColorStop::new(second, angle),
        AngularColorStop::new(second, TAU),
    ];
    vec![ConicGradient::new(UiPosition::CENTER, stops).into()]
}

/// The angle where the last colour of a turn starts. Missing: nothing is drawn.
fn angle_of(gradients: &[Gradient]) -> Option<f32> {
    match gradients.first()? {
        Gradient::Conic(slice) => slice.stops.iter().rev().nth(1)?.angle,
        _ => None,
    }
}

/// Angle that the bright hand of [`set_sweep`] covers.
const HAND: f32 = 0.22;

/// As [`set_clock`], for a picture that must still be read: only a light shade,
/// and a bright hand where it starts.
pub(super) fn set_sweep(clock: &mut Mut<BackgroundGradient>, share: f32) {
    let share = whole_steps(share);
    let open = (share > 0.0).then_some(TAU * (1.0 - share));
    if angle_of(&clock.0) == open {
        return;
    }
    let shade = super::INK.with_alpha(0.34);
    let hand = Color::srgb_u8(255, 240, 206);
    clock.0 = open.map_or_else(Vec::new, |open| {
        let stops = vec![
            AngularColorStop::new(hand.with_alpha(0.0), 0.0),
            AngularColorStop::new(hand.with_alpha(0.0), (open - HAND).max(0.0)),
            AngularColorStop::new(hand.with_alpha(0.85), open),
            AngularColorStop::new(shade, open),
            AngularColorStop::new(shade, TAU),
        ];
        vec![ConicGradient::new(UiPosition::CENTER, stops).into()]
    });
}

/// Shows which part of a wait is left, from 1 to 0.
pub(super) fn set_clock(clock: &mut Mut<BackgroundGradient>, share: f32) {
    let share = whole_steps(share);
    let open = (share > 0.0).then_some(TAU * (1.0 - share));
    if angle_of(&clock.0) != open {
        let dark = super::INK.with_alpha(0.8);
        clock.0 = open.map_or_else(Vec::new, |open| turn(dark.with_alpha(0.0), open, dark));
    }
}

/// The same on the round border of a node: what is left is the coloured part.
pub(super) fn set_arc(arc: &mut Mut<BorderGradient>, color: Color, share: f32) {
    let share = whole_steps(share);
    let end = (share > 0.0).then_some(TAU * share);
    if angle_of(&arc.0) != end {
        arc.0 = end.map_or_else(Vec::new, |end| turn(color, end, color.with_alpha(0.0)));
    }
}

/// The most parts a bar of health is cut into.
const MOST_PARTS: f32 = 12.0;

/// The dark lines that cut a bar of health in equal amounts. It remembers the
/// health they were made for.
#[derive(Component, Default)]
pub(super) struct Notches(f32);

pub(super) fn notches() -> impl Bundle {
    (
        Notches::default(),
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            top: px(0),
            width: percent(100),
            height: percent(100),
            ..default()
        },
        BackgroundGradient::default(),
        Pickable::IGNORE,
    )
}

/// How much health each part of a bar is worth: a round number.
fn part_of(max: f32) -> f32 {
    let mut step = 25.0;
    for factor in [2.0, 2.0, 2.5].into_iter().cycle() {
        if max / step <= MOST_PARTS {
            break;
        }
        step *= factor;
    }
    step
}

/// `thickness` is a part of the whole width.
pub(super) fn set_notches(
    notches: &mut Mut<Notches>,
    lines: &mut Mut<BackgroundGradient>,
    max: f32,
    thickness: f32,
) {
    if notches.0 == max || !max.is_finite() {
        return;
    }
    notches.0 = max;
    let part = part_of(max);
    let dark = super::INK.with_alpha(0.55);
    let none = dark.with_alpha(0.0);
    let mut stops = vec![ColorStop::percent(none, 0.0)];
    let mut at = part;
    while at < max * 0.995 {
        let start = at / max * 100.0;
        let end = start + thickness * 100.0;
        stops.extend([
            ColorStop::percent(none, start),
            ColorStop::percent(dark, start),
            ColorStop::percent(dark, end),
            ColorStop::percent(none, end),
        ]);
        at += part;
    }
    stops.push(ColorStop::percent(none, 100.0));
    lines.0 = vec![LinearGradient::to_right(stops).into()];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bars_are_cut_in_few_equal_parts() {
        for max in [1.0, 60.0, 300.0, 1500.0, 3400.0, 90_000.0] {
            let parts = max / part_of(max);
            assert!(parts <= MOST_PARTS, "{max}: {parts}");
        }
        assert_eq!(part_of(1200.0), 100.0);
        assert_eq!(part_of(1500.0), 250.0);
    }
}
