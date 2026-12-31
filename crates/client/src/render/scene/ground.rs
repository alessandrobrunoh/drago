//! The paint of the ground, one for all the chunks: which picture lies on each
//! tile, the areas of the spells over it, and the holes in the high ground for
//! who walks behind it. The shape is in [`super::relief`].

use bevy::{
    asset::RenderAssetUsages,
    image::{
        ImageAddressMode, ImageArrayLayout, ImageLoaderSettings, ImageSampler,
        ImageSamplerDescriptor,
    },
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::{
        AsBindGroup, Extent3d, ShaderType, TextureDimension, TextureFormat, TextureViewDescriptor,
        TextureViewDimension,
    },
    shader::ShaderRef,
};

use super::{pixels_of_height, relief::Relief, view_direction};
use crate::{actors::ActorKind, combat::damage::Dead, mounts::Riding, online::LocalPlayer};
use crate::{
    combat::{definition::Shape, shapes::Area},
    config::{MAP_SEED, MAP_SIZE},
    dungeons::Slot,
    render::{DrawSet, Drawn, dungeons, sprites::height, zoom::Zoom},
    state::AppState,
    world::{
        grid::{Ground, Map, Tile, tile_center},
        random::{cell, noise},
    },
};

/// Pictures of the ground, from the top of the file. The first ones are the rows
/// that [`material`] gives.
pub const LAYERS: u32 = 20;
/// Slabs of arenas and towers.
const PAVED: usize = 8;
/// Grass of the island in the sky.
const SKY: usize = 9;
/// Paving of the city.
const CITY: usize = 10;
/// What the picture of the map says where there is no ground.
const NOWHERE: u8 = 255;
/// Areas drawn at once, and holes, as in the shader.
const MOST: usize = 160;
const HOLES: usize = 16;
/// Pixels on each side of the pictures made here.
const PLAIN: u32 = 64;

/// The pictures that only the sides of the ground have.
#[derive(Clone, Copy, Debug)]
#[repr(u8)]
pub enum Layer {
    Cliff = 17,
    Masonry = 19,
}

pub type GroundPaint = ExtendedMaterial<StandardMaterial, GroundExtension>;

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct GroundExtension {
    #[uniform(100)]
    signals: Signals,
    /// Picture and light of each tile.
    #[texture(101, sample_type = "u_int")]
    kinds: Handle<Image>,
    #[texture(102, dimension = "2d_array")]
    #[sampler(103)]
    colors: Handle<Image>,
    #[texture(104, dimension = "2d_array")]
    reliefs: Handle<Image>,
}

impl MaterialExtension for GroundExtension {
    fn fragment_shader() -> ShaderRef {
        "shaders/ground.wesl".into()
    }
}

/// An area as the shader wants it.
#[derive(ShaderType, Clone, Copy, Debug, Default)]
struct Signal {
    place: Vec4,
    shape: Vec4,
    border: Vec4,
    inside: Vec4,
}

#[derive(ShaderType, Clone, Debug)]
struct Signals {
    list: [Signal; MOST],
    /// Middle of a body that the ground hides, and how large the hole is.
    holes: [Vec4; HOLES],
    way: Vec4,
    count: f32,
    hole_count: f32,
    pixel: f32,
    time: f32,
}

impl Default for Signals {
    fn default() -> Self {
        Self {
            list: [Signal::default(); MOST],
            holes: [Vec4::ZERO; HOLES],
            way: view_direction().extend(0.0),
            count: 0.0,
            hole_count: 0.0,
            pixel: 0.01,
            time: 0.0,
        }
    }
}

/// How an area is drawn.
#[derive(Clone, Copy, Debug)]
pub struct Mark {
    pub area: Area,
    /// Colours with their opacity.
    pub border: LinearRgba,
    pub inside: LinearRgba,
    /// Part already filled, growing until the hit.
    pub progress: f32,
}

impl Mark {
    fn pack(&self) -> Option<Signal> {
        let shape = match self.area.shape {
            Shape::Unit | Shape::Contact => return None,
            Shape::Circle { radius } => Vec3::new(0.0, radius, 0.0),
            Shape::Cone { length, angle } => Vec3::new(1.0, length, angle.to_radians() / 2.0),
            Shape::Line { length, width } | Shape::Path { length, width } => {
                Vec3::new(2.0, length, width)
            }
            Shape::Wall { length, width } => Vec3::new(3.0, width, length),
        };
        let Area {
            origin, direction, ..
        } = self.area;
        Some(Signal {
            place: Vec4::new(origin.x, origin.y, direction.x, direction.y),
            shape: shape.extend(self.progress),
            border: self.border.to_vec4(),
            inside: self.inside.to_vec4(),
        })
    }
}

/// The areas to draw in this frame, from the lowest.
#[derive(Resource, Default)]
pub struct Marks(pub Vec<Mark>);

/// The paint that every chunk wears.
#[derive(Resource)]
pub struct GroundPaintHandle(pub Handle<GroundPaint>);

pub struct GroundScenePlugin;

impl Plugin for GroundScenePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<GroundPaint>::default())
            .init_resource::<Marks>()
            .add_systems(PreStartup, prepare)
            .add_systems(OnEnter(AppState::Playing), draw_map)
            .add_systems(
                Update,
                (send_marks, use_pictures)
                    .chain()
                    .after(DrawSet::Effects)
                    .run_if(in_state(AppState::Playing)),
            );
    }
}

/// The pictures painted by `tools/models`, while they load.
#[derive(Resource)]
pub struct Painted {
    colors: Handle<Image>,
    reliefs: Handle<Image>,
}

fn prepare(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
    mut paints: ResMut<Assets<GroundPaint>>,
) {
    let load = |name: &'static str, is_srgb: bool| {
        assets
            .load_builder()
            .with_settings(move |settings: &mut ImageLoaderSettings| {
                settings.is_srgb = is_srgb;
                settings.array_layout = Some(ImageArrayLayout::RowCount { rows: LAYERS });
                settings.sampler = ImageSampler::Descriptor(repeated());
            })
            .load(name)
    };
    commands.insert_resource(Painted {
        colors: load("ground/color.png", true),
        reliefs: load("ground/relief.png", false),
    });
    let [colors, reliefs] = plain_pictures().map(|image| images.add(image));
    let paint = paints.add(ExtendedMaterial {
        base: StandardMaterial {
            perceptual_roughness: 0.95,
            ..default()
        },
        extension: GroundExtension {
            signals: Signals::default(),
            kinds: images.add(map_picture(vec![NOWHERE; 2], 1)),
            colors,
            reliefs,
        },
    });
    commands.insert_resource(GroundPaintHandle(paint));
}

fn repeated() -> ImageSamplerDescriptor {
    ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        anisotropy_clamp: 4,
        ..ImageSamplerDescriptor::linear()
    }
}

/// Changes the plain pictures with the painted ones, once they and their smaller
/// copies are there.
fn use_pictures(
    painted: Option<Res<Painted>>,
    images: Res<Assets<Image>>,
    handle: Res<GroundPaintHandle>,
    mut paints: ResMut<Assets<GroundPaint>>,
    mut commands: Commands,
) {
    let Some(painted) = painted else {
        return;
    };
    let is_ready = |image: &Handle<Image>| {
        images
            .get(image)
            .is_some_and(|image| image.texture_descriptor.mip_level_count > 1)
    };
    if is_ready(&painted.colors)
        && is_ready(&painted.reliefs)
        && let Some(mut paint) = paints.get_mut(&handle.0)
    {
        paint.extension.colors = painted.colors.clone();
        paint.extension.reliefs = painted.reliefs.clone();
        commands.remove_resource::<Painted>();
    }
}

/// One colour for each layer, with some grain: seen for the instant before the
/// painted ones are there.
fn plain_pictures() -> [Image; 2] {
    const COLORS: [u32; LAYERS as usize] = [
        0x5d8a3a, 0x7a8f3c, 0x8fa9b0, 0x54573d, 0xa88a5c, 0xb09060, 0x9c9484, 0x6e5c46, 0x9a917f,
        0x6fa04a, 0x8f8574, 0x4a3b3d, 0x6b5048, 0x3b4654, 0x55606b, 0x4b2f4d, 0x7c2f3a, 0x7b7062,
        0x4d4652, 0x857c6d,
    ];
    let mut color = Vec::new();
    let mut relief = Vec::new();
    for (layer, tone) in COLORS.into_iter().enumerate() {
        let [_, red, green, blue] = tone.to_be_bytes();
        for y in 0..PLAIN as i32 {
            for x in 0..PLAIN as i32 {
                let grain = cell(layer as u64, x / 2, y / 2);
                let soft = noise(layer as u64 ^ 9, x as f32 / 8.0, y as f32 / 8.0);
                let light = 0.82 + 0.14 * grain + 0.2 * soft;
                #[expect(clippy::cast_possible_truncation, reason = "kept within a byte")]
                #[expect(clippy::cast_sign_loss, reason = "never below zero")]
                let byte = |value: f32| value.clamp(0.0, 255.0) as u8;
                color.extend([red, green, blue].map(|channel| byte(f32::from(channel) * light)));
                color.push(byte(soft * 255.0));
                relief.extend([128, 128, 230, 255]);
            }
        }
    }
    let pile = |data: Vec<u8>, format: TextureFormat| {
        let size = Extent3d {
            width: PLAIN,
            height: PLAIN,
            depth_or_array_layers: LAYERS,
        };
        let mut image = Image::new(
            size,
            TextureDimension::D2,
            data,
            format,
            RenderAssetUsages::RENDER_WORLD,
        );
        image.texture_view_descriptor = Some(TextureViewDescriptor {
            dimension: Some(TextureViewDimension::D2Array),
            ..default()
        });
        image.sampler = ImageSampler::Descriptor(repeated());
        crate::models::add_mipmaps(&mut image);
        image
    };
    [
        pile(color, TextureFormat::Rgba8UnormSrgb),
        pile(relief, TextureFormat::Rgba8Unorm),
    ]
}

fn map_picture(data: Vec<u8>, side: u32) -> Image {
    Image::new(
        Extent3d {
            width: side,
            height: side,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rg8Uint,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// Tells the shader what lies on every tile.
fn draw_map(
    map: Res<Map>,
    handle: Res<GroundPaintHandle>,
    mut paints: ResMut<Assets<GroundPaint>>,
    mut images: ResMut<Assets<Image>>,
) {
    let side = MAP_SIZE as i32;
    let mut data = Vec::with_capacity(MAP_SIZE * MAP_SIZE * 2);
    for y in 0..side {
        for x in 0..side {
            let at = IVec2::new(x, y);
            let land = map.tile(at).filter(|tile| !tile.is_void());
            data.extend(land.map_or([NOWHERE, 0], |tile| {
                let light = light(at, tile.height().into()) * 160.0;
                #[expect(clippy::cast_possible_truncation, reason = "the light stays near one")]
                #[expect(clippy::cast_sign_loss, reason = "never below zero")]
                let light = light.clamp(0.0, 255.0) as u8;
                [material(&map, at, tile), light]
            }));
        }
    }
    if let Some(mut paint) = paints.get_mut(&handle.0) {
        paint.extension.kinds = images.add(map_picture(data, MAP_SIZE as u32));
    }
}

/// The picture on a tile.
fn material(map: &Map, at: IVec2, tile: Tile) -> u8 {
    let is_path = tile.ground() == Ground::Path;
    // Only the far side of the map has dungeons, and to ask it is slow.
    let dungeon = Slot::at(tile_center(at)).and_then(|_| dungeons::ground(at, is_path));
    let zone = tile.zone() as usize;
    let row = dungeon.unwrap_or(match tile.ground() {
        Ground::Wild => zone,
        Ground::Path if map.is_paved(at) => CITY,
        Ground::Path => 4 + zone,
        Ground::Arena => PAVED,
        Ground::Sky => SKY,
    });
    row as u8
}

/// Wide, soft patches of lighter and darker ground. High ground is nearer to
/// the light.
pub fn light(at: IVec2, height: f32) -> f32 {
    let noise =
        crate::world::random::layered_noise(MAP_SEED ^ 77, at.x as f32 / 9.0, at.y as f32 / 9.0);
    0.86 + 0.2 * noise + 0.04 * height
}

type Bodies<'w, 's> = Query<
    'w,
    's,
    (
        &'static Drawn,
        &'static ActorKind,
        Has<LocalPlayer>,
        Has<Riding>,
        Has<Dead>,
    ),
    Without<dungeons::Unseen>,
>;

fn send_marks(
    time: Res<Time>,
    map: Res<Map>,
    zoom: Res<Zoom>,
    mut marks: ResMut<Marks>,
    bodies: Bodies,
    handle: Res<GroundPaintHandle>,
    mut paints: ResMut<Assets<GroundPaint>>,
) {
    let Some(mut paint) = paints.get_mut(&handle.0) else {
        return;
    };
    let signals = &mut paint.extension.signals;
    let mut count = 0;
    // The last ones lie over the others, and tell the most.
    let extra = marks.0.len().saturating_sub(MOST);
    for signal in marks.0.drain(..).skip(extra).filter_map(|mark| mark.pack()) {
        signals.list[count] = signal;
        count += 1;
    }
    signals.count = count as f32;
    let mut holes = 0;
    let hidden = bodies
        .iter()
        .filter(|(drawn, _, is_me, _, dead)| (*is_me || !dead) && map.is_covered(drawn.0));
    for (drawn, kind, _, is_riding, _) in hidden.take(HOLES) {
        let tall = height(*kind, is_riding) / pixels_of_height();
        let middle = super::stand(&map, drawn.0) + Vec3::Y * tall / 2.0;
        signals.holes[holes] = middle.extend(tall * 0.62);
        holes += 1;
    }
    signals.hole_count = holes as f32;
    signals.pixel = 1.0 / (super::PIXELS * zoom.pixels);
    signals.time = time.elapsed_secs_wrapped();
}

/// A piece of ground, if there is any.
pub fn mesh(map: &Map, tiles: &[(IVec2, Tile)]) -> Option<Mesh> {
    let relief = Relief::of(map, tiles);
    (!relief.is_empty()).then(|| relief.into_mesh())
}
