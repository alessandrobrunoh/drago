//! Models of what comes and goes: chests, sacks, Gold, and what the dungeons have
//! to click on. Whoever draws the flat picture asks for its model with [`Stands`].

use bevy::{
    color::palettes::css, light::NotShadowCaster, platform::collections::HashMap, prelude::*,
};

use super::{
    props::{Flat, Look, Statue, facing},
    stand,
};
use crate::{
    dungeons::{DungeonId, Fixture},
    input::Pointer,
    render::DrawSet,
    world::{grid::Map, random::cell},
};

/// Where the lid of a chest is held, from the middle of its base in metres.
const HINGE: Vec3 = Vec3::new(0.0, 0.4, -0.29);
/// How far a lid opens.
const OPEN: f32 = 1.9;
/// Height of the coals of a brazier.
const COALS: f32 = 1.0;
/// Colours that are lost by a way that is closed.
const CLOSED: f32 = 0.75;

/// Asks for the model of something that has a flat picture.
#[derive(Component, Clone, Copy, Debug)]
pub struct Stands {
    pub model: &'static str,
    /// On the ground.
    pub at: Vec2,
    pub size: f32,
}

/// How open a chest is, from 0 to 1.
#[derive(Component, Default)]
pub struct Lid(pub f32);

/// The models of something, which go away with it.
#[derive(Component)]
#[relationship_target(relationship = ModelOf, linked_spawn)]
struct Models(Vec<Entity>);

#[derive(Component)]
#[relationship(relationship_target = Models)]
struct ModelOf(Entity);

#[derive(Component)]
struct LidModel;

/// Fire of a brazier, one tongue of it.
#[derive(Component)]
struct Tongue(f32);

/// What turns inside the arch of a portal.
#[derive(Component)]
struct Magic;

pub struct ObjectsPlugin;

impl Plugin for ObjectsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                make.in_set(DrawSet::Place),
                (turn_lids, show_fixtures, burn).in_set(DrawSet::Effects),
            ),
        );
    }
}

/// The model of something to click on, and how large it is.
pub fn model_of(fixture: Fixture) -> (&'static str, f32) {
    use crate::dungeons::Way;
    match fixture {
        Fixture::Portal(_) | Fixture::Exit(_) => ("portal", 1.0),
        Fixture::Chest => ("chest", 1.15),
        Fixture::SmallChest => ("chest", 0.85),
        Fixture::Brazier { .. } => ("brazier", 1.0),
        Fixture::Passage { dungeon, way, .. } => {
            // The tower climbs, and the other dungeons go down.
            let climbs = dungeon == DungeonId::Lighthouse;
            let model = match way {
                Way::On if climbs => "stairs-up",
                Way::On => "stairs-down",
                Way::Back if climbs => "stairs-down",
                Way::Back => "stairs-up",
                Way::Hole if climbs => "rope",
                Way::Hole => "hole",
                Way::Secret | Way::Shortcut => "trapdoor",
            };
            (model, 1.0)
        }
    }
}

fn magic_color(dungeon: DungeonId) -> LinearRgba {
    match dungeon {
        DungeonId::DeadDragon => LinearRgba::rgb(3.2, 0.35, 0.3),
        DungeonId::Lighthouse => LinearRgba::rgb(0.35, 1.9, 3.0),
        DungeonId::Masquerade => LinearRgba::rgb(2.6, 0.7, 3.0),
    }
}

/// Meshes and paints of the lights, made the first time.
#[derive(Default)]
struct Lights {
    arch: Handle<Mesh>,
    tongue: Handle<Mesh>,
    paints: HashMap<[u32; 3], Handle<StandardMaterial>>,
}

impl Lights {
    fn paint(
        &mut self,
        color: LinearRgba,
        materials: &mut Assets<StandardMaterial>,
    ) -> Handle<StandardMaterial> {
        let key = [color.red, color.green, color.blue].map(f32::to_bits);
        self.paints
            .entry(key)
            .or_insert_with(|| {
                materials.add(StandardMaterial {
                    base_color: color.into(),
                    unlit: true,
                    cull_mode: None,
                    ..default()
                })
            })
            .clone()
    }
}

type Asked = (Entity, &'static Stands, Option<&'static Fixture>, Has<Lid>);

fn make(
    mut commands: Commands,
    map: Res<Map>,
    asked: Query<Asked, Added<Stands>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut lights: Local<Option<Lights>>,
) {
    for (owner, it, fixture, has_lid) in &asked {
        commands.entity(owner).insert(Flat(it.model));
        let place = facing(&map, it.at, false).with_scale(Vec3::splat(it.size));
        commands.spawn((ModelOf(owner), Statue(it.model), place));
        if has_lid {
            commands.spawn((
                ModelOf(owner),
                LidModel,
                Statue("chest-lid"),
                place.mul_transform(Transform::from_translation(HINGE)),
            ));
        }
        let Some(fixture) = fixture else {
            continue;
        };
        let lights = lights.get_or_insert_with(|| Lights {
            // It goes under the threshold, where it is not seen.
            arch: meshes.add(Capsule2d::new(0.6, 1.2)),
            tongue: meshes.add(Cone::new(0.13, 0.62)),
            ..default()
        });
        match *fixture {
            Fixture::Portal(slot) | Fixture::Exit(slot) => {
                let paint = lights.paint(magic_color(slot.dungeon()), &mut materials);
                commands.spawn((
                    ModelOf(owner),
                    Magic,
                    Mesh3d(lights.arch.clone()),
                    MeshMaterial3d(paint),
                    NotShadowCaster,
                    place.mul_transform(Transform::from_xyz(0.0, 0.8, 0.0)),
                ));
            }
            Fixture::Brazier { .. } => {
                let colors = [
                    LinearRgba::rgb(4.0, 0.9, 0.12),
                    LinearRgba::rgb(4.2, 1.7, 0.3),
                    LinearRgba::rgb(3.6, 0.6, 0.08),
                ];
                for (index, color) in colors.into_iter().enumerate() {
                    let phase = index as f32 * 2.1 + it.at.x;
                    let spot = Vec2::from_angle(phase) * 0.12;
                    let at = stand(&map, it.at) + Vec3::new(spot.x, COALS, spot.y);
                    commands.spawn((
                        ModelOf(owner),
                        Tongue(phase),
                        Mesh3d(lights.tongue.clone()),
                        MeshMaterial3d(lights.paint(color, &mut materials)),
                        NotShadowCaster,
                        Transform::from_translation(at),
                    ));
                }
                commands.spawn((
                    ModelOf(owner),
                    Tongue(it.at.x),
                    PointLight {
                        color: css::ORANGE.into(),
                        intensity: 120_000.0,
                        range: 9.0,
                        ..default()
                    },
                    Transform::from_translation(stand(&map, it.at) + Vec3::Y * 1.7),
                ));
            }
            _ => {}
        }
    }
}

fn turn_lids(owners: Query<&Lid>, mut models: Query<(&ModelOf, &mut Transform), With<LidModel>>) {
    for (owner, mut place) in &mut models {
        if let Ok(lid) = owners.get(owner.0) {
            let wanted = Quat::from_rotation_x(-OPEN * lid.0);
            if place.rotation != wanted {
                place.rotation = wanted;
            }
        }
    }
}

/// What the mouse is over lights up, and what is closed has less colour.
fn show_fixtures(
    pointer: Res<Pointer>,
    fixtures: Query<&Fixture>,
    mut models: Query<(&ModelOf, &mut Look)>,
) {
    for (owner, mut look) in &mut models {
        let Ok(fixture) = fixtures.get(owner.0) else {
            continue;
        };
        let is_closed = matches!(fixture, Fixture::Passage { is_open: false, .. });
        let pale = if is_closed { CLOSED } else { 0.0 };
        let is_pointed = pointer.fixture == Some(owner.0);
        let flash = if is_pointed { 0.35 } else { 0.0 };
        if look.0.pale != pale || look.0.flash != flash {
            look.0.pale = pale;
            look.0.flash = flash;
        }
    }
}

fn burn(
    time: Res<Time>,
    fixtures: Query<&Fixture>,
    mut tongues: Query<(&ModelOf, &Tongue, &mut Transform, &mut Visibility)>,
    mut magic: Query<&mut Transform, (With<Magic>, Without<Tongue>)>,
) {
    let clock = time.elapsed_secs_wrapped();
    for (owner, tongue, mut place, mut visibility) in &mut tongues {
        let is_lit = matches!(fixtures.get(owner.0), Ok(Fixture::Brazier { is_lit: true }));
        visibility.set_if_neq(if is_lit {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        // Quick and never the same, like a true fire.
        let beat = clock * 11.0 + tongue.0 * 5.0;
        let jump = cell(3, beat as i32, tongue.0 as i32);
        let tall = 0.8 + 0.25 * (beat * 0.9).sin() + 0.25 * jump;
        place.scale = Vec3::new(1.0, tall, 1.0);
    }
    for mut place in &mut magic {
        let breath = 1.0 + 0.02 * (clock * 2.4).sin();
        place.scale.x = breath;
    }
}
