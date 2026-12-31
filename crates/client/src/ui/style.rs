//! Both sheets have the same cut lines. Changing material never changes
//! layout, focus, scroll position or the entities handling pointer input.
use bevy::prelude::*;

use crate::{
    render::atlas::{Atlas, Sheet},
    settings::{Settings, Theme},
};

pub(super) const BUTTON_TINT: Color = Color::srgb(0.86, 0.86, 0.86);

#[derive(Component)]
#[require(ImageNode)]
pub(super) enum Surface {
    Frame,
    Trim,
    Paper,
    Ribbon,
    Button,
}

impl Surface {
    fn image(&self, image: Handle<Image>) -> ImageNode {
        let (rect, inset) = match self {
            Self::Frame | Self::Paper => (Rect::new(0., 0., 24., 24.), 7.),
            Self::Trim => (Rect::new(36., 0., 48., 12.), 2.),
            Self::Ribbon => (Rect::new(24., 0., 36., 12.), 3.),
            Self::Button => (Rect::new(24., 12., 36., 24.), 2.),
        };
        ImageNode {
            image,
            color: if matches!(self, Self::Button) {
                BUTTON_TINT
            } else {
                Color::WHITE
            },
            rect: Some(rect),
            // Around the padding and inside the border, which has a color of its
            // own: by default it would lie on what is inside.
            visual_box: VisualBox::PaddingBox,
            image_mode: NodeImageMode::Sliced(TextureSlicer {
                border: BorderRect::all(inset),
                max_corner_scale: 2.,
                ..default()
            }),
            ..default()
        }
    }
}

pub(super) fn heading(atlas: &Atlas, text: impl Into<String>) -> impl Bundle {
    (
        Node {
            padding: UiRect::axes(px(12), px(6)),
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

pub(super) fn apply(
    settings: Res<Settings>,
    atlas: Res<Atlas>,
    mut last: Local<Option<Theme>>,
    mut surfaces: Query<(Ref<Surface>, &mut ImageNode, &mut BackgroundColor)>,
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
    let (sheet, dark, paper, ink) = match theme {
        Theme::Leather => (
            Sheet::Leather,
            Color::srgb_u8(55, 32, 38),
            Color::srgb_u8(236, 213, 168),
            Color::srgb_u8(58, 34, 48),
        ),
        Theme::Iron => (
            Sheet::Iron,
            Color::srgb_u8(31, 27, 46),
            Color::srgb_u8(42, 32, 54),
            super::TEXT,
        ),
    };
    for (surface, mut image, mut background) in &mut surfaces {
        if changed || surface.is_changed() {
            *image = surface.image(atlas.image(sheet));
            match *surface {
                Surface::Frame => background.0 = dark,
                Surface::Paper => background.0 = paper,
                Surface::Ribbon | Surface::Button | Surface::Trim => {}
            }
        }
    }
    for (label, mut color) in &mut labels {
        if changed || label.is_added() {
            color.0 = ink;
        }
    }
    let faded = match theme {
        Theme::Leather => Color::srgb_u8(125, 92, 85),
        Theme::Iron => super::MUTED,
    };
    for (label, mut color) in &mut muted {
        if changed || label.is_added() {
            color.0 = faded;
        }
    }
    // Deeper on the light paper of leather.
    let (better, worse) = match theme {
        Theme::Leather => (Color::srgb_u8(32, 105, 40), Color::srgb_u8(179, 32, 44)),
        Theme::Iron => (super::TAB_COLORS[4], super::TAB_COLORS[1]),
    };
    for (label, mut color) in &mut changes {
        if changed || label.is_added() {
            color.0 = match *label {
                PaperChange::Better => better,
                PaperChange::Worse => worse,
            };
        }
    }
}
