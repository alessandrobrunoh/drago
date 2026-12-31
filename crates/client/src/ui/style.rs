//! The shapes of the interface: flat colours, round corners, no pictures.
//! Changing theme never changes layout, focus, scroll position or the entities
//! handling pointer input.
use std::f32::consts::TAU;

use bevy::prelude::*;

use super::{Paint, SLOT};
use crate::{
    render::atlas::Atlas,
    settings::{Settings, Theme},
};

/// Corners of a whole window, of a page inside it and of all the rest.
const WINDOW: BorderRadius = BorderRadius::px(16.0, 16.0, 16.0, 16.0);
const PAGE: BorderRadius = BorderRadius::px(12.0, 12.0, 12.0, 12.0);
pub(super) const ROUND: BorderRadius = BorderRadius::px(8.0, 8.0, 8.0, 8.0);
/// For what lies inside something round, a few pixels from its border.
pub(super) const INNER: BorderRadius = BorderRadius::px(5.0, 5.0, 5.0, 5.0);

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum Surface {
    /// A window.
    Frame,
    /// A box or a slot. It keeps the colour it is given.
    Trim,
    /// The page of a window, where the words are [`PaperText`].
    Paper,
    /// The band of a title, and what is chosen.
    Ribbon,
    /// Something to click. It keeps the colour it is given.
    Button,
}

impl Surface {
    fn corners(self) -> BorderRadius {
        match self {
            Self::Frame => WINDOW,
            Self::Paper => PAGE,
            Self::Trim | Self::Ribbon | Self::Button => ROUND,
        }
    }

    /// Only for windows, to lift them off the world.
    pub(super) fn shadow(self) -> BoxShadow {
        if self != Self::Frame {
            return BoxShadow(Vec::new());
        }
        BoxShadow::new(
            Color::srgba(0.04, 0.02, 0.09, 0.55),
            px(0),
            px(8),
            px(0),
            px(22),
        )
    }
}

/// A border with light from above: it makes a flat box look thick.
pub(super) fn raised(color: Color) -> BorderColor {
    let mut border = BorderColor::all(color.darker(0.1));
    border.top = color.lighter(0.12);
    border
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
        children![super::label(atlas, text, 28., Color::WHITE)],
    )
}

#[derive(Component)]
pub(super) struct PaperText;

pub(super) fn paper_text(atlas: &Atlas, text: impl Into<String>, size: f32) -> impl Bundle {
    (
        PaperText,
        Text::new(text),
        atlas.interface_font(size),
        TextColor(super::TEXT),
        Pickable::IGNORE,
    )
}

/// Words on [`Surface::Paper`] that matter less.
#[derive(Component)]
pub(super) struct PaperMuted;

pub(super) fn paper_muted(atlas: &Atlas, text: impl Into<String>, size: f32) -> impl Bundle {
    (
        PaperMuted,
        Text::new(text),
        atlas.interface_font(size),
        TextColor(super::MUTED),
        Pickable::IGNORE,
    )
}

/// Words on [`Surface::Paper`] that tell whether a change is for the better.
#[derive(Component, Clone, Copy)]
pub(super) enum PaperChange {
    Better,
    Worse,
}

/// The colours that change with the theme.
struct Colors {
    window: Color,
    paper: Color,
    ribbon: Color,
    ink: Color,
    faded: Color,
    better: Color,
    worse: Color,
}

impl Colors {
    fn of(theme: Theme) -> Self {
        match theme {
            Theme::Leather => Self {
                window: Color::srgb_u8(44, 29, 53),
                paper: Color::srgb_u8(255, 239, 212),
                ribbon: Color::srgb_u8(205, 54, 58),
                ink: Color::srgb_u8(52, 32, 62),
                faded: Color::srgb_u8(126, 96, 116),
                // Deeper on the light paper.
                better: Color::srgb_u8(20, 116, 62),
                worse: Color::srgb_u8(196, 28, 58),
            },
            Theme::Iron => Self {
                window: Color::srgb_u8(29, 26, 51),
                paper: Color::srgb_u8(44, 39, 75),
                ribbon: Color::srgb_u8(66, 84, 214),
                ink: super::TEXT,
                faded: super::MUTED,
                better: super::TAB_COLORS[4],
                worse: super::TAB_COLORS[1],
            },
        }
    }
}

type Shapes = (
    Ref<'static, Surface>,
    &'static mut BackgroundColor,
    &'static mut BorderColor,
    Option<&'static mut Paint>,
);

pub(super) fn apply(
    settings: Res<Settings>,
    mut last: Local<Option<Theme>>,
    mut surfaces: Query<Shapes>,
    mut labels: Query<
        (Ref<PaperText>, &mut TextColor),
        (Without<PaperMuted>, Without<PaperChange>),
    >,
    mut muted: Query<(Ref<PaperMuted>, &mut TextColor), (Without<PaperText>, Without<PaperChange>)>,
    mut changes: Query<
        (Ref<PaperChange>, &mut TextColor),
        (Without<PaperText>, Without<PaperMuted>),
    >,
) {
    let theme = settings.theme;
    let changed = *last != Some(theme);
    *last = Some(theme);
    let colors = Colors::of(theme);
    for (surface, mut background, mut border, paint) in &mut surfaces {
        if !changed && !surface.is_changed() {
            continue;
        }
        match *surface {
            Surface::Frame => {
                background.0 = colors.window;
                *border = raised(colors.window.lighter(0.08));
            }
            Surface::Paper => {
                background.0 = colors.paper;
                *border = BorderColor::all(colors.paper.darker(0.08));
            }
            Surface::Ribbon => {
                background.0 = colors.ribbon;
                // What was chosen lights up from this colour too.
                if let Some(mut paint) = paint {
                    paint.0 = colors.ribbon;
                }
            }
            Surface::Trim => {}
            Surface::Button => {
                if background.0.is_fully_transparent() {
                    background.0 = SLOT;
                }
            }
        }
    }
    for (label, mut color) in &mut labels {
        if changed || label.is_added() {
            color.0 = colors.ink;
        }
    }
    for (label, mut color) in &mut muted {
        if changed || label.is_added() {
            color.0 = colors.faded;
        }
    }
    for (label, mut color) in &mut changes {
        if changed || label.is_added() {
            color.0 = match *label {
                PaperChange::Better => colors.better,
                PaperChange::Worse => colors.worse,
            };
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
pub(super) const RIM: f32 = 4.0;
/// With [`RIM`], the most at which the rim still covers a square corner.
pub(super) const RIM_CORNERS: BorderRadius = BorderRadius::px(13.0, 13.0, 13.0, 13.0);

/// What is cut by its parent has square corners: this dark border, over it,
/// makes them round. `outside` is how far it goes out of the node it is in.
pub(super) fn rim(outside: f32) -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            left: px(-outside),
            right: px(-outside),
            top: px(-outside),
            bottom: px(-outside),
            border: px(RIM).all(),
            border_radius: RIM_CORNERS,
            ..default()
        },
        BorderColor::all(super::INK),
        Pickable::IGNORE,
    )
}

/// Steps in a whole turn of a clock: in between nothing has to be drawn again.
const CLOCK_STEPS: f32 = 120.0;

/// A dark slice over a round picture, closing like the hand of a clock. It
/// starts empty: see [`set_clock`].
pub(super) fn clock() -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            top: px(0),
            width: percent(100),
            height: percent(100),
            border_radius: BorderRadius::MAX,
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

/// The angle given to [`turn`]. Missing: nothing is drawn.
fn angle_of(gradients: &[Gradient]) -> Option<f32> {
    match gradients.first()? {
        Gradient::Conic(slice) => slice.stops.get(1)?.angle,
        _ => None,
    }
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
        for max in [1.0, 60.0, 300.0, 1180.0, 3400.0, 90_000.0] {
            let parts = max / part_of(max);
            assert!(parts <= MOST_PARTS, "{max}: {parts}");
        }
        assert_eq!(part_of(1180.0), 100.0);
    }
}
