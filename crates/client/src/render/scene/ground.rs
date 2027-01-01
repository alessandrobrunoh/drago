//! The paint of the ground, one for all the chunks: which picture lies on each
//! tile, the areas of the spells over it, and the holes in the high ground for
//! who walks behind it. The shape is in [`super::relief`].

use bevy::{
    asset::RenderAssetUsages,
    image::{
        ImageAddressMode, ImageArrayLayout, ImageLoaderSettings, ImageSampler,
        ImageSamplerDescriptor,
    },
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, Extent3d, Face, RenderPipelineDescriptor, ShaderType,
        SpecializedMeshPipelineError, TextureDimension, TextureFormat, TextureViewDescriptor,
        TextureViewDimension,
    },
    shader::ShaderRef,
};

use super::{Canvas, effects::strokes::grain, lens::Lens, pixels_of_height, relief::Relief};
use crate::{actors::ActorKind, combat::damage::Dead, mounts::Riding, online::LocalPlayer};
use crate::{
    combat::{
        definition::{Look, Shape},
        shapes::Area,
    },
    config::{MAP_SEED, MAP_SIZE},
    dungeons::Slot,
    render::{DrawSet, Drawn, dungeons, sprites::height, zoom::Zoom},
    state::AppState,
    world::grid::{Ground, Map, Tile, tile_center},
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
const MOST: usize = 128;
const HOLES: usize = 16;
/// The ground around the camera is divided into squares that know which areas
/// touch them, or every pixel would ask all of them: how many squares for each
/// side, and how many metres each one has.
const SQUARES: usize = 32;
const SQUARE: f32 = 2.0;

/// The pictures that only the sides of the ground have.
#[derive(Clone, Copy, Debug)]
#[repr(u8)]
pub enum Layer {
    Cliff = 17,
    Masonry = 19,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
#[bind_group_data(GroundKey)]
pub struct GroundPaint {
    #[uniform(0)]
    signals: Signals,
    /// Picture and light of each tile.
    #[texture(1, sample_type = "u_int")]
    kinds: Handle<Image>,
    #[texture(2, dimension = "2d_array")]
    #[sampler(3)]
    colors: Handle<Image>,
    /// Noises for what the spells do to the ground.
    #[texture(4)]
    grain: Handle<Image>,
    /// Somebody is behind it. Otherwise it hides all that it covers, and the video
    /// card does not paint it for nothing.
    has_holes: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct GroundKey {
    has_holes: bool,
}

impl From<&GroundPaint> for GroundKey {
    fn from(paint: &GroundPaint) -> Self {
        Self {
            has_holes: paint.has_holes,
        }
    }
}

impl Material for GroundPaint {
    fn fragment_shader() -> ShaderRef {
        "shaders/ground.wesl".into()
    }

    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if key.bind_group_data.has_holes
            && let Some(fragment) = &mut descriptor.fragment
        {
            fragment.shader_defs.push("HAS_HOLES".into());
        }
        descriptor.primitive.cull_mode = Some(Face::Back);
        Ok(())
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
    /// One bit for each area that touches a square.
    squares: [UVec4; SQUARES * SQUARES],
    /// Middle of a body that the ground hides, and how large the hole is.
    holes: [Vec4; HOLES],
    /// Where the camera is.
    eye: Vec4,
    /// Corner of the first square.
    corner: Vec2,
    hole_count: f32,
    pixel: f32,
    time: f32,
}

impl Default for Signals {
    fn default() -> Self {
        Self {
            list: [Signal::default(); MOST],
            squares: [UVec4::ZERO; SQUARES * SQUARES],
            holes: [Vec4::ZERO; HOLES],
            eye: Vec4::Y,
            corner: Vec2::ZERO,
            hole_count: 0.0,
            pixel: 0.01,
            time: 0.0,
        }
    }
}

impl Signals {
    /// Empties the squares and puts them around a point of the ground.
    fn clear(&mut self, middle: Vec2) {
        self.squares.fill(UVec4::ZERO);
        let half = SQUARES as f32 * SQUARE / 2.0;
        self.corner = ((middle - half) / SQUARE).floor() * SQUARE;
    }

    fn put(&mut self, index: usize, signal: Signal) {
        self.list[index] = signal;
        // As the shader measures it, with the light around the line.
        let reach = signal.shape.y + signal.shape.z + 0.25;
        let origin = signal.place.truncate().truncate() - self.corner;
        let last = SQUARES as f32 - 1.0;
        let from = ((origin - reach) / SQUARE).floor().max(Vec2::ZERO);
        let to = ((origin + reach) / SQUARE).floor().min(Vec2::splat(last));
        if from.x > to.x || from.y > to.y {
            return;
        }
        let (from, to) = (from.as_uvec2(), to.as_uvec2());
        for y in from.y..=to.y {
            for x in from.x..=to.x {
                let low = Vec2::new(x as f32, y as f32) * SQUARE;
                let nearest = origin.clamp(low, low + SQUARE);
                if nearest.distance_squared(origin) <= reach * reach {
                    let square = &mut self.squares[y as usize * SQUARES + x as usize];
                    square[index / 32] |= 1 << (index % 32);
                }
            }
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
    /// What covers the ground inside. Nothing for what is only a sign.
    pub matter: Option<Look>,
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
        // The matter goes together with the kind of shape.
        let matter = self.matter.map_or(0, |look| look as usize + 1) as f32;
        let shape = shape + Vec3::X * 4.0 * matter;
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
pub struct Painted(Handle<Image>);

fn prepare(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
    mut paints: ResMut<Assets<GroundPaint>>,
) {
    let painted = assets
        .load_builder()
        .with_settings(|settings: &mut ImageLoaderSettings| {
            settings.array_layout = Some(ImageArrayLayout::RowCount { rows: LAYERS });
            settings.sampler = ImageSampler::Descriptor(repeated());
        })
        .load("ground/color.png");
    commands.insert_resource(Painted(painted));
    let paint = paints.add(GroundPaint {
        signals: Signals::default(),
        kinds: images.add(map_picture(vec![NOWHERE; 2], 1)),
        colors: images.add(plain_pictures()),
        grain: images.add(grain()),
        has_holes: true,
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
    let is_ready = images
        .get(&painted.0)
        .is_some_and(|image| image.texture_descriptor.mip_level_count > 1);
    if is_ready && let Some(mut paint) = paints.get_mut(&handle.0) {
        paint.colors = painted.0.clone();
        commands.remove_resource::<Painted>();
    }
}

/// One colour for each layer, for the instant before the painted ones are there.
fn plain_pictures() -> Image {
    const COLORS: [u32; LAYERS as usize] = [
        0x72663f, 0x625938, 0x7e6a5a, 0x574952, 0xa57d5b, 0x725040, 0x836c5f, 0x7b6462, 0x857068,
        0x848152, 0x8d756b, 0x58353d, 0x856760, 0x59565e, 0x565a6a, 0x55474a, 0x633333, 0x7b655f,
        0x584551, 0x7b6767,
    ];
    let data = COLORS.into_iter().flat_map(|tone| {
        let [_, red, green, blue] = tone.to_be_bytes();
        [red, green, blue, 128]
    });
    let size = Extent3d {
        width: 1,
        height: 1,
        depth_or_array_layers: LAYERS,
    };
    let mut image = Image::new(
        size,
        TextureDimension::D2,
        data.collect(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_view_descriptor = Some(TextureViewDescriptor {
        dimension: Some(TextureViewDimension::D2Array),
        ..default()
    });
    image.sampler = ImageSampler::Descriptor(repeated());
    image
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
        paint.kinds = images.add(map_picture(data, MAP_SIZE as u32));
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

pub(super) fn send_marks(
    time: Res<Time>,
    map: Res<Map>,
    zoom: Res<Zoom>,
    canvas: Res<Canvas>,
    mut marks: ResMut<Marks>,
    bodies: Bodies,
    lens: Res<Lens>,
    handle: Res<GroundPaintHandle>,
    mut paints: ResMut<Assets<GroundPaint>>,
    mut played: Local<f32>,
) {
    let Some(mut paint) = paints.get_mut(&handle.0) else {
        return;
    };
    *played += time.delta_secs();
    let signals = &mut paint.signals;
    signals.clear(lens.target().xz());
    signals.eye = lens.eye().extend(0.0);
    // The last ones lie over the others, and tell the most.
    let extra = marks.0.len().saturating_sub(MOST);
    let packed = marks.0.drain(..).skip(extra).filter_map(|mark| mark.pack());
    for (index, signal) in packed.enumerate() {
        signals.put(index, signal);
    }
    let mut holes = 0;
    let hidden = bodies
        .iter()
        .filter(|(.., is_me, _, dead)| *is_me || !dead)
        .map(|(drawn, kind, _, is_riding, _)| {
            let tall = height(*kind, is_riding) / pixels_of_height();
            (super::stand(&map, drawn.0) + Vec3::Y * tall / 2.0, tall)
        })
        .filter(|&(middle, tall)| {
            // The feet are the first to go behind a cliff.
            let feet = middle - Vec3::Y * tall * 0.4;
            lens.sees(middle, tall) && (lens.is_hidden(&map, feet) || lens.is_hidden(&map, middle))
        });
    for (middle, tall) in hidden.take(HOLES) {
        signals.holes[holes] = middle.extend(tall * 0.62);
        holes += 1;
    }
    signals.hole_count = holes as f32;
    signals.pixel = 1.0 / (super::PIXELS * zoom.pixels * canvas.part);
    signals.time = time.elapsed_secs_wrapped();
    // At the beginning it is ready for them, or the video card would have to learn
    // it in the middle of a fight.
    paint.has_holes = holes > 0 || *played < 1.0;
}

/// A piece of ground, if there is any.
pub fn mesh(map: &Map, tiles: &[(IVec2, Tile)]) -> Option<Mesh> {
    let relief = Relief::of(map, tiles);
    (!relief.is_empty()).then(|| relief.into_mesh())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_square_knows_the_areas_that_touch_it() {
        let mut signals = Signals::default();
        signals.clear(Vec2::new(100.0, 40.0));
        let circle = |at: Vec2, radius: f32| Signal {
            place: Vec4::new(at.x, at.y, 1.0, 0.0),
            shape: Vec4::new(0.0, radius, 0.0, 0.0),
            ..default()
        };
        signals.put(40, circle(Vec2::new(101.0, 41.0), 0.5));
        // Out of what is seen: it must touch nothing.
        signals.put(3, circle(Vec2::new(300.0, 41.0), 5.0));
        let touched: Vec<usize> = (0..signals.squares.len())
            .filter(|&it| signals.squares[it] != UVec4::ZERO)
            .collect();
        assert_eq!(touched, [SQUARES * SQUARES / 2 + SQUARES / 2]);
        assert_eq!(signals.squares[touched[0]], UVec4::new(0, 1 << 8, 0, 0));
    }
}
