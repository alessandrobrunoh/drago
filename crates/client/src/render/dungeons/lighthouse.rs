//! What is seen only in the lighthouse: the dark over everything, with a hole
//! around whatever shines. It lies above the effects and below the numbers.
//!
//! It is a small picture, painted here and drawn with one sprite: each of its
//! pixels covers [`TEXEL`] pixels of the art, and the edges of the light are soft.

use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    ecs::system::SystemParam,
    image::ImageSampler,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    sprite::Anchor,
    window::PrimaryWindow,
};

use crate::{
    actors::{ActorKind, Position},
    combat::{
        cast::{ActiveSpell, Casting, LockedAim, step_area},
        definition::{Motion, Shape, SpellDef},
        shapes::Area,
    },
    dungeons::{
        Fixture, Way,
        lighthouse::{
            Shade, is_dark,
            light::{BRAZIER_LIGHT, NEAR, SPELL_LIGHT},
        },
    },
    input::Pointer,
    mounts::Riding,
    online::LocalPlayer,
    render::{
        DrawSet, Drawn,
        ground::prop_spot,
        scene::{PIXELS, lens::Lens, stand, view_direction},
        sprites::{half_width, height},
        standing,
    },
    state::AppState,
    world::{
        grid::{Map, Prop, tile_of},
        iso::TILE_WIDTH,
    },
};

/// Beyond the walls, and in the dark.
pub(super) const NIGHT: Color = Color::srgb_u8(10, 11, 28);
/// Color that a brazier gives to what is around it.
const EMBERS: Color = Color::srgb_u8(255, 128, 44);

/// Above the effects, below names and numbers.
const LAYER_DARK: f32 = 250.0;
/// Pixels of the art under each pixel of the dark.
const TEXEL: f32 = 4.0;
/// Size of the picture: enough for most windows. It only grows, because a new
/// picture may be missing in the first frame.
const LEAST: UVec2 = UVec2::new(168, 98);
/// Tiles from the player at which nothing can be on the screen any more.
const SIGHT: f32 = 36.0;

/// How opaque the dark is, from no light to full light.
const MURK: [f32; 7] = [0.97, 0.9, 0.78, 0.6, 0.38, 0.16, 0.0];
/// How strong the color of the fire is, from its border to its middle.
const HEAT: [f32; 5] = [0.0, 0.014, 0.032, 0.055, 0.085];
/// Tones between the first and the last of [`MURK`] and of [`HEAT`].
const TONES: [usize; 2] = [64, 24];
/// Parts of the radius where the light starts to fade, and where it ends.
const FADE: [f32; 2] = [0.62, 1.12];
/// Part of the radius that a fire colors.
const WARMTH: f32 = 0.9;
/// How fast a light grows or goes out: higher is faster.
const EASE: f32 = 10.0;
/// Seconds for each step of the flicker, and change of the radius.
const FLICKER_TIME: f32 = 0.11;
const FLICKER: [f32; 8] = [0.0, 0.012, -0.008, 0.02, -0.015, 0.006, 0.014, -0.01];

/// The plinths of the braziers, among the furniture.
const PLINTH: Prop = Prop::Stump;

/// In the dark, where the player on this screen cannot see it. Only where the
/// rules run: a client is not even told that it exists.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct Unseen;

/// The dark, and the lights that open it.
#[derive(Component)]
struct Dark {
    holes: Vec<Hole>,
    size: UVec2,
    /// What the picture shows now.
    pixels: Vec<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Source {
    Fire,
    /// Something to be found in the dark: a dead brazier, a door.
    Mark,
    Body,
    Spell,
}

/// A light, on the screen.
#[derive(Clone, Copy, Debug)]
struct Hole {
    source: Source,
    /// Middle of the light on the ground.
    ground: Vec2,
    /// The same on the screen, in art pixels, and how large it looks there.
    at: Vec2,
    scale: f32,
    /// In tiles, now and once it has grown.
    radius: f32,
    wanted: f32,
    /// Pixels above the ground that are lit as much as it: whoever stands there
    /// is seen up to the name.
    tall: f32,
    /// Light in the middle, from 0 to 1.
    strength: f32,
}

pub(super) fn build(app: &mut App) {
    app.add_systems(
        Update,
        (
            bring_dark.in_set(DrawSet::Dress),
            hide_unseen.in_set(DrawSet::Place),
            paint_dark.in_set(DrawSet::Effects),
        ),
    );
}

/// Place of the bowl over its plinth, which stands slightly off the middle of
/// the tile like all the furniture.
pub(super) fn on_plinth(map: &Map, at: Vec2) -> Transform {
    let mut place = standing(map, plinth_spot(at));
    place.translation.z += 0.01;
    place
}

pub(super) fn plinth_spot(at: Vec2) -> Vec2 {
    prop_spot(tile_of(at), PLINTH)
}

fn hide_unseen(
    mut commands: Commands,
    me: Single<Entity, With<LocalPlayer>>,
    mut characters: Query<(Entity, Option<&Shade>, Has<Unseen>, &mut Visibility), With<ActorKind>>,
) {
    for (entity, shade, was_unseen, mut visibility) in &mut characters {
        let is_unseen = shade.is_some_and(|shade| !shade.is_seen_by(*me));
        if is_unseen == was_unseen {
            continue;
        }
        if is_unseen {
            commands.entity(entity).insert(Unseen);
            *visibility = Visibility::Hidden;
        } else {
            commands.entity(entity).remove::<Unseen>();
            *visibility = Visibility::Inherited;
        }
    }
}

/// Only while the player is in the lighthouse.
fn bring_dark(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    me: Single<&Position, With<LocalPlayer>>,
    dark: Query<Entity, With<Dark>>,
) {
    if !is_dark(me.0) {
        for entity in &dark {
            commands.entity(entity).despawn();
        }
        return;
    }
    if !dark.is_empty() {
        return;
    }
    let pixels = tint(0.0, 0.0).repeat((LEAST.x * LEAST.y) as usize);
    commands.spawn((
        Sprite {
            image: images.add(picture(LEAST, pixels.clone())),
            custom_size: Some(LEAST.as_vec2() * TEXEL),
            ..default()
        },
        Anchor::TOP_LEFT,
        Transform::from_xyz(0.0, 0.0, LAYER_DARK),
        NoFrustumCulling,
        Dark {
            holes: Vec::new(),
            size: LEAST,
            pixels,
        },
        DespawnOnExit(AppState::Playing),
    ));
}

fn picture(size: UVec2, pixels: Vec<u8>) -> Image {
    let mut image = Image::new(
        Extent3d {
            width: size.x,
            height: size.y,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::linear();
    image
}

/// Whatever opens the dark. What the rules count as light is drawn at least as
/// wide as it is.
#[derive(SystemParam)]
struct Shining<'w, 's> {
    map: Res<'w, Map>,
    pointer: Res<'w, Pointer>,
    fixtures: Query<'w, 's, (Entity, &'static Fixture, &'static Position)>,
    characters: Query<'w, 's, Shiner, Without<Unseen>>,
    spells: Query<'w, 's, &'static ActiveSpell>,
}

type Shiner = (
    &'static Drawn,
    &'static ActorKind,
    Has<LocalPlayer>,
    Has<Riding>,
    Option<&'static Casting>,
);

impl Shining<'_, '_> {
    fn holes(&self, me: Vec2) -> Vec<Hole> {
        let mut holes = Vec::new();
        let mut add = |source, ground: Vec2, wanted: f32, tall: f32, strength: f32| {
            if ground.distance(me) < SIGHT {
                holes.push(Hole {
                    source,
                    ground,
                    at: Vec2::ZERO,
                    scale: 1.0,
                    radius: 0.0,
                    wanted,
                    tall,
                    strength,
                });
            }
        };
        for (entity, fixture, at) in &self.fixtures {
            match fixture {
                Fixture::Brazier { is_lit: true } => {
                    add(Source::Fire, at.0, BRAZIER_LIGHT, 0.0, 1.0);
                }
                // Its last ember is enough to find it again.
                Fixture::Brazier { is_lit: false } => add(Source::Mark, at.0, 0.9, 34.0, 0.45),
                Fixture::Exit(_) | Fixture::Portal(_) => add(Source::Mark, at.0, 2.2, 40.0, 1.0),
                // A secret has to be looked for.
                Fixture::Passage {
                    way: Way::Secret, ..
                }
                | Fixture::Chest
                | Fixture::SmallChest => add(Source::Mark, at.0, 0.9, 10.0, 0.45),
                // The way to go on is seen better when it opens.
                Fixture::Passage { is_open, .. } => {
                    let strength = if *is_open { 1.0 } else { 0.6 };
                    add(Source::Mark, at.0, 1.8, 30.0, strength);
                }
            }
            // What is written over it must be read.
            if self.pointer.fixture == Some(entity) {
                add(Source::Mark, at.0, 1.8, 80.0, 0.85);
            }
        }
        for (drawn, &kind, is_me, is_riding, casting) in &self.characters {
            if is_me {
                add(Source::Body, drawn.0, NEAR, 24.0, 1.0);
            } else {
                // Whoever is seen is seen well: it includes its name.
                let wide = half_width(kind, is_riding) / (TILE_WIDTH / 2.0) + 0.8;
                add(
                    Source::Body,
                    drawn.0,
                    wide,
                    height(kind, is_riding) + 6.0,
                    0.85,
                );
            }
            // The warnings on the ground are never a surprise.
            if let Some(casting) = casting
                && let Some(area) = threat(casting.spell.def(), 0, &casting.aim, drawn.0)
            {
                let (middle, radius) = around(&area);
                add(Source::Spell, middle, radius, 0.0, 0.6);
            }
        }
        for active in &self.spells {
            let aim = &active.aim;
            add(Source::Spell, aim.origin, SPELL_LIGHT, 0.0, 1.0);
            if let Some(area) = threat(active.spell.def(), active.next_step, aim, aim.origin) {
                let (middle, radius) = around(&area);
                add(Source::Spell, middle, radius, 0.0, 0.6);
            }
        }
        holes
    }
}

/// Area that a spell is about to hit.
fn threat(def: &SpellDef, step: usize, aim: &LockedAim, caster: Vec2) -> Option<Area> {
    if let Some(Motion::Dash { distance, .. }) = def.motion {
        return Some(Area {
            shape: Shape::Line {
                length: distance,
                width: 1.0,
            },
            origin: caster,
            direction: aim.direction,
        });
    }
    let step = def.steps.get(step)?;
    Some(step_area(def, step, aim, caster, aim.point))
}

/// A circle that covers most of an area.
fn around(area: &Area) -> (Vec2, f32) {
    let ahead = |length: f32| area.origin + area.direction * length;
    match area.shape {
        Shape::Unit | Shape::Contact => (area.origin, 1.0),
        Shape::Circle { radius } => (area.origin, radius + 0.8),
        Shape::Cone { length, .. } => (ahead(length * 0.55), length * 0.6 + 0.8),
        Shape::Line { length, .. } | Shape::Path { length, .. } => {
            (ahead(length * 0.5), length * 0.5 + 0.8)
        }
        Shape::Wall { length, .. } => (area.origin, length * 0.5 + 0.8),
    }
}

/// Lights grow and go out in a moment, and follow who moves.
fn ease(holes: &mut Vec<Hole>, now: Vec<Hole>, seconds: f32) {
    /// Tiles that the same light can move from a frame to the next one.
    const STEP: f32 = 0.9;
    // The first time there is nothing to grow from.
    let share = if holes.is_empty() {
        1.0
    } else {
        1.0 - (-EASE * seconds).exp()
    };
    for hole in holes.iter_mut() {
        hole.wanted = 0.0;
    }
    for next in now {
        let same = holes
            .iter_mut()
            .filter(|hole| hole.wanted == 0.0 && hole.source == next.source)
            .filter(|hole| hole.ground.distance(next.ground) < STEP)
            .min_by(|a, b| {
                let away = |hole: &Hole| hole.ground.distance_squared(next.ground);
                away(a).total_cmp(&away(b))
            });
        match same {
            Some(hole) => {
                *hole = Hole {
                    radius: hole.radius,
                    ..next
                };
            }
            None => holes.push(next),
        }
    }
    for hole in holes.iter_mut() {
        hole.radius += (hole.wanted - hole.radius) * share;
    }
    holes.retain(|hole| hole.wanted > 0.0 || hole.radius > 0.15);
}

fn paint_dark(
    time: Res<Time>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Transform, &Projection), (With<Camera2d>, Without<Dark>)>,
    me: Single<&Drawn, With<LocalPlayer>>,
    lens: Res<Lens>,
    shining: Shining,
    dark: Single<(&mut Dark, &mut Sprite, &mut Transform)>,
    mut images: ResMut<Assets<Image>>,
) {
    let (mut dark, mut sprite, mut transform) = dark.into_inner();
    let (camera, projection) = *camera;
    let Projection::Orthographic(projection) = projection else {
        return;
    };
    ease(&mut dark.holes, shining.holes(me.0), time.delta_secs());
    for hole in &mut dark.holes {
        hole.at = lens.feet(&shining.map, hole.ground);
        hole.scale = lens.scale(stand(&shining.map, hole.ground)).unwrap_or(1.0);
    }

    let view = window.size() * projection.scale;
    let size = dark.size.max((view / TEXEL).ceil().as_uvec2() + 4);
    // Its pixels never move on the ground, or the edges would tremble.
    let middle = camera.translation.truncate() / TEXEL;
    let half = size.as_vec2() / 2.0;
    let corner = (middle + Vec2::new(-half.x, half.y)).round().as_ivec2();
    let place = (corner.as_vec2() * TEXEL).extend(LAYER_DARK);
    if transform.translation != place {
        transform.translation = place;
    }

    let step = (time.elapsed_secs() / FLICKER_TIME) as usize;
    let pixels = paint(&dark.holes, corner, size, step);
    if size != dark.size {
        dark.size = size;
        sprite.image = images.add(picture(size, pixels.clone()));
        sprite.custom_size = Some(size.as_vec2() * TEXEL);
        dark.pixels = pixels;
    } else if pixels != dark.pixels {
        if let Some(mut image) = images.get_mut(&sprite.image) {
            image.data = Some(pixels.clone());
        }
        dark.pixels = pixels;
    }
}

/// The picture of the dark. `corner` is the pixel at the top left, counted from
/// the origin of the world with Y pointing up.
fn paint(holes: &[Hole], corner: IVec2, size: UVec2, step: usize) -> Vec<u8> {
    let (width, height) = (size.x as usize, size.y as usize);
    let mut light = vec![0.0_f32; width * height];
    let mut heat = vec![0.0_f32; width * height];
    // From the corner of the picture, with Y pointing down.
    let origin = corner.as_vec2() * TEXEL;
    // Seen from above, a circle on the ground is wider than it is tall.
    let circle = Vec2::new(1.0, -view_direction().y) * PIXELS;
    for hole in holes {
        let is_fire = hole.source == Source::Fire;
        let radius = if is_fire {
            // Not all together.
            let phase = (hole.ground.x + hole.ground.y).abs() as usize;
            hole.radius * (1.0 + FLICKER[(step + phase) % FLICKER.len()])
        } else {
            hole.radius
        };
        if radius < 0.05 {
            continue;
        }
        let at = Vec2::new(hole.at.x - origin.x, origin.y - hole.at.y);
        let tile = circle * hole.scale;
        let tall = hole.tall * hole.scale;
        let reach = tile * radius * FADE[1];
        let from = (at - reach - Vec2::new(0.0, tall)) / TEXEL;
        let to = (at + reach) / TEXEL;
        let span = |from: f32, to: f32, limit: usize| {
            let clamp = |value: f32| value.clamp(0.0, limit as f32) as usize;
            clamp(from.floor())..clamp(to.ceil())
        };
        for y in span(from.y, to.y, height) {
            let down = (y as f32 + 0.5) * TEXEL - at.y;
            // From the feet up to the head it is the same distance.
            let down = if down < 0.0 {
                (down + tall).min(0.0)
            } else {
                down
            };
            for x in span(from.x, to.x, width) {
                let across = (x as f32 + 0.5) * TEXEL - at.x;
                let part = (Vec2::new(across, down) / tile).length() / radius;
                let index = y * width + x;
                let edge = ((FADE[1] - part) / (FADE[1] - FADE[0])).clamp(0.0, 1.0);
                let smooth = edge * edge * (3.0 - 2.0 * edge) * hole.strength;
                light[index] = light[index].max(smooth);
                if is_fire {
                    heat[index] = heat[index].max(1.0 - part / WARMTH);
                }
            }
        }
    }

    let part = |tone: usize, tones: usize| tone as f32 / (tones - 1) as f32;
    let mut palette = [[[0; 4]; TONES[1]]; TONES[0]];
    for (dim, row) in palette.iter_mut().enumerate() {
        for (warm, color) in row.iter_mut().enumerate() {
            *color = tint(part(dim, TONES[0]), part(warm, TONES[1]));
        }
    }
    let tone = |part: f32, tones: usize| (part.clamp(0.0, 1.0) * (tones - 1) as f32) as usize;
    light
        .iter()
        .zip(&heat)
        .flat_map(|(&light, &heat)| palette[tone(light, TONES[0])][tone(heat, TONES[1])])
        .collect()
}

/// Value at a part of a row of steps, from 0 to 1, and between them.
fn along(steps: &[f32], part: f32) -> f32 {
    let at = part * (steps.len() - 1) as f32;
    let first = (at as usize).min(steps.len() - 2);
    steps[first].lerp(steps[first + 1], at - first as f32)
}

/// The dark with the color of the fire over it, as one color. The graphics card
/// blends linear colors, so they are mixed in the same way here.
fn tint(light: f32, warm: f32) -> [u8; 4] {
    let (murk, heat) = (along(&MURK, light), along(&HEAT, warm));
    let alpha = heat + murk * (1.0 - heat);
    if alpha <= 0.0 {
        return [0; 4];
    }
    let (night, embers) = (NIGHT.to_linear(), EMBERS.to_linear());
    let mix = |night: f32, embers: f32| (embers * heat + night * murk * (1.0 - heat)) / alpha;
    let color = LinearRgba::new(
        mix(night.red, embers.red),
        mix(night.green, embers.green),
        mix(night.blue, embers.blue),
        alpha,
    );
    Srgba::from(color).to_u8_array()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: UVec2 = UVec2::new(120, 80);
    const CORNER: IVec2 = IVec2::new(-60, 40);

    fn hole(source: Source, wanted: f32) -> Hole {
        Hole {
            source,
            ground: Vec2::ZERO,
            at: Vec2::ZERO,
            scale: 1.0,
            radius: wanted,
            wanted,
            tall: 0.0,
            strength: 1.0,
        }
    }

    /// Opacity of the dark some tiles to the right of the middle.
    fn murk(pixels: &[u8], tiles: f32) -> u8 {
        // Along the X axis of the screen a tile is its diagonal.
        let x = 60 + (tiles * TILE_WIDTH / std::f32::consts::SQRT_2 / TEXEL) as usize;
        pixels[(40 * SIZE.x as usize + x) * 4 + 3]
    }

    #[test]
    fn a_light_opens_the_dark_as_far_as_the_rules_say() {
        let pixels = paint(&[hole(Source::Spell, 4.0)], CORNER, SIZE, 0);
        assert_eq!(pixels.len(), (SIZE.x * SIZE.y * 4) as usize);
        assert_eq!(murk(&pixels, 0.0), 0);
        assert_eq!(murk(&pixels, 2.0), 0);
        assert!(murk(&pixels, 3.9) < 240);
        assert!(murk(&pixels, 5.0) > 240);
    }

    #[test]
    fn lights_grow_and_go_out_little_by_little() {
        let mut holes = vec![hole(Source::Body, 2.0)];
        ease(
            &mut holes,
            vec![hole(Source::Body, 2.0), hole(Source::Fire, 6.0)],
            0.016,
        );
        assert_eq!(holes.len(), 2);
        assert!(holes[1].radius > 0.0);
        ease(&mut holes, vec![hole(Source::Body, 2.0)], 0.016);
        assert_eq!(holes.len(), 2);
        for _ in 0..60 {
            ease(&mut holes, vec![hole(Source::Body, 2.0)], 0.016);
        }
        assert_eq!(holes.len(), 1);
    }
}
