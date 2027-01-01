//! What makes a crowd readable: a ring of the side under every fighter, its
//! health in the same color, a mark over who opens an engage and a circle on the
//! ground where it goes.

use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use drago_clash::{Clash, army::Army, tally::Tally};
use drago_client::{
    actors::ActorKind,
    battle::Team,
    combat::{
        damage::{Dead, Health},
        definition::Shape,
        shapes::Area,
    },
    render::{
        DrawSet, Drawn,
        scene::{
            ground::{Mark, Marks},
            lens::Lens,
        },
        sprites::height,
    },
    state::AppState,
    ui::{GOLD, INK},
    world::{grid::Map, iso::LAYER_LABEL},
};

use crate::watch::Watching;

pub const BLUE: Color = Color::srgb_u8(72, 156, 255);
pub const ROSSO: Color = Color::srgb_u8(244, 70, 72);
/// Seconds that the circle of an engage stays.
const CIRCLE: f32 = 3.5;

pub fn color(side: Team) -> Color {
    match side {
        Team::Blue => BLUE,
        Team::Red => ROSSO,
    }
}

/// Triangles with their colors, in art pixels.
#[derive(Default)]
struct Shapes {
    positions: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl Shapes {
    fn quad(&mut self, corners: [Vec2; 4], color: Color) {
        let first = self.positions.len() as u32;
        let color = color.to_linear().to_f32_array();
        for corner in corners {
            self.positions.push([corner.x, corner.y, 0.0]);
            self.colors.push(color);
        }
        self.indices.extend([0, 1, 2, 0, 2, 3].map(|at| first + at));
    }

    fn bar(&mut self, left_bottom: Vec2, size: Vec2, color: Color) {
        let (x, y) = (Vec2::X * size.x, Vec2::Y * size.y);
        self.quad(
            [
                left_bottom,
                left_bottom + x,
                left_bottom + x + y,
                left_bottom + y,
            ],
            color,
        );
    }

    fn diamond(&mut self, middle: Vec2, half: f32, color: Color) {
        self.quad(
            [
                middle + Vec2::Y * half,
                middle + Vec2::X * half,
                middle - Vec2::Y * half,
                middle - Vec2::X * half,
            ],
            color,
        );
    }

    fn into_mesh(mut self) -> Mesh {
        if self.positions.is_empty() {
            // An empty mesh cannot be sent to the graphics card.
            self.positions.extend([[0.0; 3]; 3]);
            self.colors.extend([[0.0; 4]; 3]);
            self.indices.extend([0, 1, 2]);
        }
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        .with_inserted_indices(Indices::U32(self.indices))
    }
}

/// The marks over the heads. Those under the feet are painted on the ground.
#[derive(Component)]
struct Over;

/// A circle on the ground.
fn ring(middle: Vec2, radius: f32, color: Color, border: f32, inside: f32) -> Mark {
    Mark {
        area: Area {
            shape: Shape::Circle { radius },
            origin: middle,
            direction: Vec2::X,
        },
        border: color.with_alpha(border).into(),
        inside: color.with_alpha(inside).into(),
        progress: 0.0,
        matter: None,
    }
}

pub struct MarksPlugin;

impl Plugin for MarksPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Playing), prepare)
            .add_systems(Update, draw.in_set(DrawSet::Effects));
    }
}

fn prepare(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn((
        Over,
        Mesh2d(meshes.add(Shapes::default().into_mesh())),
        MeshMaterial2d(materials.add(ColorMaterial::default())),
        Transform::from_xyz(0.0, 0.0, LAYER_LABEL + 2.0),
        NoFrustumCulling,
        DespawnOnExit(AppState::Playing),
    ));
}

fn draw(
    clash: Option<Res<Clash>>,
    army: Res<Army>,
    tally: Res<Tally>,
    watching: Res<Watching>,
    (map, lens): (Res<Map>, Res<Lens>),
    fighters: Query<(&Drawn, &Health), Without<Dead>>,
    layer: Single<&Mesh2d, With<Over>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut marks: ResMut<Marks>,
) {
    let Some(clash) = clash else {
        return;
    };
    let ground = &mut marks.0;
    let mut over = Shapes::default();
    let rise = height(ActorKind::Player, false) + 5.0;

    for (at, mind) in army.minds.iter().enumerate() {
        let Ok((drawn, health)) = fighters.get(mind.entity) else {
            continue;
        };
        let top = lens.label(&map, drawn.0, Vec2::Y * rise);
        let side = color(mind.side);
        ground.push(ring(drawn.0, 0.5, side, 0.9, 0.3));
        if mind.is_played {
            ground.push(ring(drawn.0, 0.66, GOLD, 0.9, 0.0));
        }

        // Who plays sees the bars of the game, with their shields.
        if !watching.plays {
            let corner = top + Vec2::new(-11.0, -1.0);
            over.bar(corner - 1.0, Vec2::new(24.0, 5.0), INK);
            let full = (22.0 * health.fraction()).ceil();
            over.bar(corner, Vec2::new(full, 3.0), side);
        }

        let is_opening = army
            .squads
            .get(mind.squad)
            .is_some_and(|squad| squad.stage.is_engaged() && squad.initiators.contains(&at));
        if is_opening {
            let head = top + Vec2::new(0.0, 11.0);
            over.diamond(head, 6.0, INK);
            over.diamond(head, 4.0, GOLD);
        }
    }

    for engage in &tally.engages {
        let age = clash.clock - engage.started;
        if !(0.0..CIRCLE).contains(&age) {
            continue;
        }
        let fade = 1.0 - (age / CIRCLE).powi(2);
        // Wide at first and closing on the point, to draw the eye there.
        let closing = 2.2 + 2.8 * (1.0 - age * 2.0).max(0.0);
        ground.push(ring(engage.at, closing, color(engage.side), fade, 0.0));
        ground.push(ring(engage.at, closing - 0.16, GOLD, fade, 0.0));
    }

    if let Some(mut current) = meshes.get_mut(&layer.0) {
        *current = over.into_mesh();
    }
}
