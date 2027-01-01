//! The metal of the interface: pieces of one picture, laid over the colour of a
//! node. Each theme has a picture of its own, with the same places: both are
//! made by `tools/models/interface.js`.

use bevy::{
    asset::RenderAssetUsages,
    image::{ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    sprite::SliceScaleMode,
    ui::VisualBox,
};

use super::{Paint, style::Surface};
use crate::settings::{Settings, Theme};

/// Pixels of the picture for each one of the interface.
const TIMES: f32 = 2.0;
/// The usual border with [`Theme::Iron`].
const STEEL: Color = Color::srgb_u8(136, 152, 178);

/// What a node is made of. It never changes the size of the node.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Skin {
    /// A whole window.
    Window,
    /// Only its border, for a map.
    Map,
    /// The round frame of a face.
    Portrait,
    /// The square frame of a spell, larger than its icon.
    Slot,
    /// The round frame of what is not a spell.
    Ring,
    /// The band of a title.
    Title,
    /// What was chosen among many.
    Chosen,
    /// Something to click. Its border is as the one of the node.
    Raised,
    /// A box that holds something. Its border is as the one of the node.
    Well,
    /// The plate of a key.
    Key,
    /// What holds a bar, pointed at both ends.
    Track,
    Life,
    Foe,
    Mana,
    Mount,
    Cast,
}

impl Skin {
    /// Where it is in the picture: left, top, width and height.
    const fn place(self) -> [f32; 4] {
        match self {
            Self::Window => [4.0, 4.0, 256.0, 256.0],
            Self::Map => [268.0, 4.0, 192.0, 192.0],
            Self::Portrait => [468.0, 4.0, 192.0, 192.0],
            Self::Slot => [668.0, 4.0, 160.0, 160.0],
            Self::Ring => [836.0, 4.0, 160.0, 160.0],
            Self::Title => [4.0, 268.0, 160.0, 80.0],
            Self::Chosen => [172.0, 268.0, 64.0, 64.0],
            Self::Raised => [244.0, 268.0, 64.0, 64.0],
            Self::Well => [316.0, 268.0, 64.0, 64.0],
            Self::Key => [388.0, 268.0, 64.0, 44.0],
            Self::Track => [460.0, 268.0, 128.0, 56.0],
            Self::Life => [596.0, 268.0, 96.0, 40.0],
            Self::Foe => [700.0, 268.0, 96.0, 40.0],
            Self::Mana => [804.0, 268.0, 96.0, 40.0],
            Self::Mount => [908.0, 268.0, 96.0, 40.0],
            Self::Cast => [596.0, 316.0, 96.0, 40.0],
        }
    }

    /// The part at each side that is never stretched, across and down. Missing:
    /// the whole piece is.
    const fn corners(self) -> Option<[f32; 2]> {
        match self {
            Self::Window => Some([60.0, 60.0]),
            Self::Map => Some([56.0, 56.0]),
            Self::Portrait | Self::Slot | Self::Ring => None,
            Self::Title => Some([32.0, 16.0]),
            Self::Chosen | Self::Raised | Self::Well => Some([12.0, 12.0]),
            Self::Key => Some([16.0, 14.0]),
            Self::Track => Some([28.0, 0.0]),
            Self::Life | Self::Foe | Self::Mana | Self::Mount | Self::Cast => Some([16.0, 0.0]),
        }
    }

    /// Whether it takes the colour of the border.
    const fn is_tinted(self) -> bool {
        matches!(self, Self::Raised | Self::Well)
    }

    fn mode(self) -> NodeImageMode {
        let Some([across, down]) = self.corners() else {
            return NodeImageMode::Stretch;
        };
        // The marks of the metal of a window are repeated, not pulled.
        let middle = match self {
            Self::Window | Self::Map => SliceScaleMode::Tile {
                stretch_value: 1.0 / TIMES,
            },
            _ => SliceScaleMode::Stretch,
        };
        NodeImageMode::Sliced(TextureSlicer {
            border: BorderRect::axes(across, down),
            center_scale_mode: middle,
            sides_scale_mode: middle,
            max_corner_scale: 1.0 / TIMES,
        })
    }

    fn picture(
        self,
        image: Handle<Image>,
        theme: Theme,
        border: Option<&BorderColor>,
    ) -> ImageNode {
        let [left, top, width, height] = self.place();
        ImageNode {
            image,
            rect: Some(Rect::new(left, top, left + width, top + height)),
            image_mode: self.mode(),
            visual_box: VisualBox::BorderBox,
            color: self.color(theme, border),
            ..default()
        }
    }

    fn color(self, theme: Theme, border: Option<&BorderColor>) -> Color {
        match border {
            // The usual border is of the metal of the theme. Any other says
            // something, and stays as it is.
            Some(border) if self.is_tinted() && border.bottom == super::EDGE => match theme {
                Theme::Leather => super::EDGE,
                Theme::Iron => STEEL,
            },
            Some(border) if self.is_tinted() => border.bottom,
            _ => Color::WHITE,
        }
    }
}

/// What the bars over the heads are made of.
#[derive(Clone, Copy)]
pub(crate) enum HeadPiece {
    /// The dark metal, with its points.
    Frame,
    /// Light on top, for any colour.
    Fill,
    Plain,
}

/// The picture of each theme, in the order of [`Theme::ALL`].
#[derive(Resource)]
pub(crate) struct Metal([Handle<Image>; 2]);

impl FromWorld for Metal {
    fn from_world(world: &mut World) -> Self {
        let assets = world.resource::<AssetServer>();
        let load = |name: &str| {
            assets
                .load_builder()
                .with_settings(|settings: &mut ImageLoaderSettings| {
                    settings.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor::linear());
                    settings.asset_usage = RenderAssetUsages::RENDER_WORLD;
                })
                .load(format!("ui/{name}.png"))
        };
        Self([load("bronze"), load("iron")])
    }
}

impl Metal {
    /// A piece of a bar of the world. They are all of bronze, on one picture, so
    /// they are drawn together.
    pub(crate) fn over_head(&self, piece: HeadPiece, color: Color, size: Vec2) -> Sprite {
        // Not up to the border of the plain ones, to not take what is around.
        let rect = match piece {
            HeadPiece::Frame => Rect::new(4.0, 356.0, 340.0, 412.0),
            HeadPiece::Fill => Rect::new(356.0, 357.0, 372.0, 395.0),
            HeadPiece::Plain => Rect::new(392.0, 360.0, 400.0, 368.0),
        };
        Sprite {
            image: self.0[0].clone(),
            rect: Some(rect),
            color,
            custom_size: Some(size),
            ..default()
        }
    }

    fn of(&self, theme: Theme) -> Handle<Image> {
        let index = match theme {
            Theme::Leather => 0,
            Theme::Iron => 1,
        };
        self.0[index].clone()
    }
}

type Bare = (
    Entity,
    &'static Node,
    Option<&'static Surface>,
    Option<&'static Paint>,
    Option<&'static Skin>,
    Option<&'static mut BorderColor>,
);

type Unseen = Or<(Added<Node>, Added<Paint>, Changed<Surface>)>;

/// The most important button of a window is red: it is made of the same hot
/// metal as what is chosen.
fn of_button(skin: Skin, paint: Option<&Paint>) -> Skin {
    match (skin, paint) {
        (Skin::Raised, Some(paint)) if paint.0 == super::RED => Skin::Chosen,
        _ => skin,
    }
}

/// Gives a skin to surfaces, to buttons and to boxes with a border, as soon as
/// they are there. What has a skin or corners of its own keeps them.
pub(super) fn choose(
    mut commands: Commands,
    mut nodes: Query<Bare, (Unseen, Without<ImageNode>)>,
    mut worn: Query<(&Surface, Option<&Paint>, &mut Skin), (Changed<Surface>, With<ImageNode>)>,
) {
    for (entity, node, surface, paint, skin, border) in &mut nodes {
        let is_button = paint.is_some();
        let has_border = node.border.left != px(0) && node.border.top != px(0);
        if skin.is_some() {
            continue;
        }
        let own_corners = node.border_radius != BorderRadius::ZERO;
        let skin = match surface {
            Some(surface) => surface.skin(is_button),
            None if own_corners || !has_border => continue,
            None if is_button => Skin::Raised,
            None => Skin::Well,
        };
        // A dark box over the world has at least a thin border.
        if surface == Some(&Surface::Trim)
            && let Some(mut border) = border
            && *border == BorderColor::default()
        {
            *border = BorderColor::all(super::EDGE);
        }
        commands.entity(entity).insert(of_button(skin, paint));
    }
    for (surface, paint, mut skin) in &mut worn {
        skin.set_if_neq(of_button(surface.skin(paint.is_some()), paint));
    }
}

type Touched = (
    &'static Paint,
    &'static BackgroundColor,
    &'static Skin,
    &'static mut ImageNode,
);

/// Hot metal hides the colour under it, so it is what lights up under the mouse.
pub(super) fn light_up(mut buttons: Query<Touched, Changed<BackgroundColor>>) {
    for (paint, back, skin, mut picture) in &mut buttons {
        if *skin != Skin::Chosen {
            continue;
        }
        let light = if back.0 == paint.0 { 1.0 } else { 1.22 };
        let color = Color::srgb(light, light, light);
        if picture.color != color {
            picture.color = color;
        }
    }
}

type Dressed = (
    Entity,
    Ref<'static, Skin>,
    Option<Ref<'static, BorderColor>>,
    Option<&'static mut ImageNode>,
);

/// Lays the picture over what has a skin, and follows the theme and the borders.
pub(super) fn dress(
    mut commands: Commands,
    settings: Res<Settings>,
    metal: Res<Metal>,
    mut last: Local<Option<Theme>>,
    mut nodes: Query<Dressed>,
) {
    let is_new_theme = last.replace(settings.theme) != Some(settings.theme);
    for (entity, skin, border, picture) in &mut nodes {
        let is_new = skin.is_changed() || is_new_theme;
        let is_painted = skin.is_tinted() && border.as_ref().is_some_and(|it| it.is_changed());
        if !is_new && !is_painted {
            continue;
        }
        let border = border.as_deref();
        let theme = settings.theme;
        match picture {
            Some(mut picture) if is_new => {
                let color = picture.color;
                *picture = skin.picture(metal.of(theme), theme, border);
                // What somebody else dimmed stays so with another theme.
                if !skin.is_tinted() && !skin.is_changed() {
                    picture.color = color;
                }
            }
            Some(mut picture) => {
                let color = skin.color(theme, border);
                if picture.color != color {
                    picture.color = color;
                }
            }
            None => {
                let picture = skin.picture(metal.of(theme), theme, border);
                commands.entity(entity).try_insert(picture);
            }
        }
    }
}
