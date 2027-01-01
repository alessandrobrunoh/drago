//! Where the effects are painted, new in every frame. All the strokes of the
//! brush are one mesh and all the solid pieces another one: two hundred spells
//! are drawn as fast as one, and no entity is born or dies for a spark.
//!
//! What to paint is decided in [`crate::render::effects`].

pub mod forms;
pub mod strokes;

use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

use super::{
    ground::{Mark, Marks},
    lens::Lens,
    stand, view_direction,
};
use crate::{
    combat::{
        definition::{Look, Shape},
        shapes::Area,
    },
    items::catalog::Rune,
    render::DrawSet,
    state::AppState,
    world::grid::Map,
};
use forms::{ChipPaint, Form, Forms, REST};
use strokes::{BRUSH, Stroke, StrokePaint, TONE, tones};

/// Quads and corners of the pieces in one frame, at most.
const MOST_STROKES: usize = 9000;
const MOST_CORNERS: usize = 90_000;
/// Metres over the ground of what lies on it.
const LIFT: f32 = 0.04;
/// Metres of a piece of what lies on uneven ground.
const PATCH: f32 = 0.6;
/// How much stronger what covers the ground is when it is of an enemy.
const HOSTILE: f32 = 1.35;

/// How much a stone shines when it is full of fire: see `chips.wesl`.
pub const MOLTEN: f32 = 2.0;

/// Across the view, towards the right of the screen.
pub fn across() -> Vec3 {
    Vec3::new(1.0, 0.0, -1.0) * std::f32::consts::FRAC_1_SQRT_2
}

/// Towards the top of the screen.
pub fn upwards() -> Vec3 {
    across().cross(view_direction())
}

/// The measure of a [`Stroke::Sigil`].
pub fn sign(rune: Rune) -> f32 {
    match rune {
        Rune::Fire => 0.0,
        Rune::Stone => 1.0,
        Rune::Holy => 2.0,
        Rune::Arcane => 3.0,
    }
}

/// How a stroke is painted, wherever it goes.
#[derive(Clone, Copy, Debug)]
pub struct Dab {
    pub stroke: Stroke,
    pub look: Look,
    pub seed: f32,
    /// From 0, just born, to 1, gone.
    pub age: f32,
    /// How much of it is left: most of the strokes get thinner, see
    /// [`Stroke::fades`].
    pub alpha: f32,
    /// Multiplies the colours.
    pub power: f32,
    pub measure: f32,
    /// Metres towards the camera, not to sink into the ground. Nobody sees it:
    /// nothing gets smaller with the distance.
    pub pull: f32,
}

impl Dab {
    pub fn new(stroke: Stroke, look: Look) -> Self {
        Self {
            stroke,
            look,
            seed: 0.0,
            age: 0.0,
            alpha: 1.0,
            power: 1.0,
            measure: 0.0,
            pull: 0.0,
        }
    }

    pub fn seed(self, seed: f32) -> Self {
        Self {
            seed: seed.fract(),
            ..self
        }
    }

    pub fn age(self, age: f32) -> Self {
        Self { age, ..self }
    }

    pub fn alpha(self, alpha: f32) -> Self {
        Self { alpha, ..self }
    }

    pub fn power(self, power: f32) -> Self {
        Self { power, ..self }
    }

    pub fn measure(self, measure: f32) -> Self {
        Self { measure, ..self }
    }

    pub fn pull(self, pull: f32) -> Self {
        Self { pull, ..self }
    }

    /// The dab to paint, and by how much its width has to be multiplied.
    fn thinned(self) -> (Self, f32) {
        if self.stroke.fades() {
            (self, 1.0)
        } else {
            (self.alpha(self.alpha.min(1.0).ceil()), self.alpha.min(1.0))
        }
    }
}

/// What is painted in this frame. Anybody can add to it during
/// [`DrawSet::Effects`].
#[derive(Resource, Default)]
pub struct Canvas {
    places: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    brushes: Vec<[f32; 4]>,
    tones: Vec<[f32; 3]>,
    /// How near the camera each quad is.
    nearness: Vec<f32>,
    chips: Chipped,
    /// What covers the ground: the ground itself paints it, up and down with its
    /// steps.
    pools: Vec<Mark>,
    forms: Forms,
    /// The part of the world on the screen.
    sight: Option<Lens>,
    /// What is painted now comes from an enemy: the areas on the ground are a
    /// little stronger.
    pub is_hostile: bool,
}

#[derive(Default)]
struct Chipped {
    places: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    colors: Vec<[f32; 4]>,
    rests: Vec<[f32; 3]>,
}

impl Canvas {
    /// Whether something of this size can be on the screen.
    pub fn sees(&self, at: Vec3, reach: f32) -> bool {
        self.sight.is_none_or(|lens| lens.sees(at, reach))
    }

    pub fn strokes(&self) -> usize {
        self.nearness.len()
    }

    pub fn corners(&self) -> usize {
        self.chips.places.len()
    }

    /// Four corners, counter-clockwise from the low left, with their place in
    /// the stroke.
    fn quad(&mut self, dab: &Dab, corners: [(Vec3, Vec2); 4]) {
        if self.strokes() >= MOST_STROKES || dab.alpha <= 0.0 {
            return;
        }
        let towards = -view_direction();
        let pull = towards * dab.pull;
        let brush = [
            f32::from(dab.stroke as u8),
            dab.seed,
            dab.age.clamp(0.0, 1.0),
            dab.look as usize as f32,
        ];
        let tone = [dab.alpha, dab.power, dab.measure];
        let mut middle = Vec3::ZERO;
        for (at, uv) in corners {
            middle += at;
            self.places.push((at + pull).to_array());
            self.uvs.push(uv.to_array());
            self.brushes.push(brush);
            self.tones.push(tone);
        }
        self.nearness.push((middle / 4.0 + pull).dot(towards));
    }

    fn sheet(&mut self, dab: &Dab, middle: Vec3, right: Vec3, up: Vec3) {
        let far = 1.0 + dab.stroke.halo();
        if !self.sees(middle, (right.length() + up.length()) * far) {
            return;
        }
        let corner = |x: f32, y: f32| {
            let at = Vec2::new(x, y) * far;
            (middle + right * at.x + up * at.y, at)
        };
        self.quad(
            dab,
            [
                corner(-1.0, -1.0),
                corner(1.0, -1.0),
                corner(1.0, 1.0),
                corner(-1.0, 1.0),
            ],
        );
    }

    /// Looks at the camera. `half` is half of its size, in metres of the screen,
    /// and `turn` goes counter-clockwise.
    pub fn face(&mut self, dab: Dab, at: Vec3, half: Vec2, turn: f32) {
        let (dab, left) = dab.thinned();
        let half = half * left;
        let (sine, cosine) = turn.sin_cos();
        let right = across() * cosine + upwards() * sine;
        let up = upwards() * cosine - across() * sine;
        self.sheet(&dab, at, right * half.x, up * half.y);
    }

    /// Stands on the ground, with its foot at `at`.
    pub fn upright(&mut self, dab: Dab, at: Vec3, half: f32, tall: f32) {
        let (dab, left) = dab.thinned();
        let up = Vec3::Y * tall / 2.0;
        self.sheet(&dab, at + up, across() * half * left, up);
    }

    /// From one point to another, looking at the camera: its `x` goes from -1 to
    /// 1 along the way.
    pub fn streak(&mut self, dab: Dab, from: Vec3, to: Vec3, half: f32) {
        let (dab, left) = dab.thinned();
        let way = to - from;
        let side = view_direction().cross(way).normalize_or(upwards());
        self.sheet(&dab, (from + to) / 2.0, way / 2.0, side * half * left);
    }

    /// Through many points, looking at the camera: its `x` goes from 0 to 1.
    /// `half` tells half of its width at each part of the way.
    pub fn ribbon(&mut self, dab: Dab, points: &[Vec3], half: impl Fn(f32) -> f32) {
        if points.len() < 2 || !points.iter().any(|at| self.sees(*at, 1.0)) {
            return;
        }
        let (dab, left) = dab.thinned();
        let last = points.len() - 1;
        let far = 1.0 + dab.stroke.halo();
        let edges = |index: usize| {
            let way = points[(index + 1).min(last)] - points[index.saturating_sub(1)];
            let part = index as f32 / last as f32;
            let side = view_direction().cross(way).normalize_or(upwards());
            let side = side * half(part) * left * far;
            (points[index] - side, points[index] + side, part)
        };
        for index in 0..last {
            let (low, high, from) = edges(index);
            let (next_low, next_high, to) = edges(index + 1);
            self.quad(
                &dab,
                [
                    (low, Vec2::new(from, -far)),
                    (next_low, Vec2::new(to, -far)),
                    (next_high, Vec2::new(to, far)),
                    (high, Vec2::new(from, far)),
                ],
            );
        }
    }

    /// The way of a blade around `middle`: from an angle to another, on the plane
    /// of two directions. The point goes along `reach`, the hand along `hold`.
    pub fn sweep(
        &mut self,
        dab: Dab,
        middle: Vec3,
        [ahead, aside]: [Vec3; 2],
        [from, to]: [f32; 2],
        [hold, reach]: [f32; 2],
    ) {
        if !self.sees(middle, reach) {
            return;
        }
        let (dab, left) = dab.thinned();
        let hold = reach - (reach - hold) * left;
        // The light goes beyond the point.
        let halo = dab.stroke.halo();
        let far = 1.0 + halo;
        let beyond = reach + (reach - hold) * halo / 2.0;
        // Short ones, or the inner border of a blade has steps.
        let parts = ((to - from).abs() / 0.07).ceil().clamp(4.0, 40.0) as usize;
        let edge = |part: usize| {
            let part = part as f32 / parts as f32;
            let turn = from + (to - from) * part;
            let way = ahead * turn.cos() + aside * turn.sin();
            (middle + way * hold, middle + way * beyond, part)
        };
        for part in 0..parts {
            let (inner, outer, x) = edge(part);
            let (next_inner, next_outer, next_x) = edge(part + 1);
            self.quad(
                &dab,
                [
                    (inner, Vec2::new(x, -1.0)),
                    (next_inner, Vec2::new(next_x, -1.0)),
                    (next_outer, Vec2::new(next_x, far)),
                    (outer, Vec2::new(x, far)),
                ],
            );
        }
    }

    /// The matter of a look that covers a round area of the ground: burnt earth,
    /// light, mist. The line around it is that of who it belongs to, painted by
    /// `render/signals`.
    pub fn pool(&mut self, look: Look, map: &Map, middle: Vec2, radius: f32, alpha: f32) {
        if alpha <= 0.0 || radius <= 0.0 || !self.sees(stand(map, middle), radius) {
            return;
        }
        let alpha = if self.is_hostile {
            alpha * HOSTILE
        } else {
            alpha
        };
        let color = LinearRgba::from_vec3(tones(look).at(0.6));
        self.pools.push(Mark {
            area: Area {
                shape: Shape::Circle { radius },
                origin: middle,
                direction: Vec2::X,
            },
            border: color.with_alpha(0.0),
            inside: color.with_alpha(alpha.min(1.0)),
            progress: 0.0,
            matter: Some(look),
        });
    }

    /// Lies on the ground, up and down with it. Its positive `y` goes along
    /// `way`.
    pub fn carpet(&mut self, dab: Dab, map: &Map, middle: Vec2, half: Vec2, way: Vec2) {
        let at = stand(map, middle);
        if !self.sees(at, half.length()) {
            return;
        }
        let right = Vec2::new(-way.y, way.x);
        let count = |half: f32| (half * 2.0 / PATCH).ceil().clamp(1.0, 12.0) as usize;
        let (columns, rows) = (count(half.x), count(half.y));
        let place = |x: f32, y: f32| middle + right * half.x * x + way * half.y * y;
        let part = |index: usize, count: usize| index as f32 / count as f32 * 2.0 - 1.0;
        let height = |column: usize, row: usize| {
            let x = part(column, columns) + 1.0 / columns as f32;
            let y = part(row, rows) + 1.0 / rows as f32;
            stand(map, place(x, y)).y
        };
        let is_even = (0..rows)
            .flat_map(|row| (0..columns).map(move |column| (column, row)))
            .all(|(column, row)| height(column, row) == at.y);
        // One piece is enough where the ground is even.
        let (columns, rows) = if is_even { (1, 1) } else { (columns, rows) };
        for row in 0..rows {
            for column in 0..columns {
                let y = if is_even { at.y } else { height(column, row) } + LIFT;
                let corner = |column: usize, row: usize| {
                    let uv = Vec2::new(part(column, columns), part(row, rows));
                    let ground = place(uv.x, uv.y);
                    (Vec3::new(ground.x, y, ground.y), uv)
                };
                self.quad(
                    &dab,
                    [
                        corner(column, row),
                        corner(column + 1, row),
                        corner(column + 1, row + 1),
                        corner(column, row + 1),
                    ],
                );
            }
        }
    }

    /// One tile of the ground, painted with something that goes on in the next
    /// one: its `uv` is the place on the ground.
    pub fn tile(&mut self, dab: Dab, map: &Map, middle: Vec2) {
        let at = stand(map, middle);
        if !self.sees(at, 1.0) {
            return;
        }
        let corner = |x: f32, y: f32| {
            let ground = middle + Vec2::new(x, y);
            (Vec3::new(ground.x, at.y + LIFT, ground.y), ground)
        };
        self.quad(
            &dab,
            [
                corner(-0.5, 0.5),
                corner(0.5, 0.5),
                corner(0.5, -0.5),
                corner(-0.5, -0.5),
            ],
        );
    }

    /// Between two lines, given by pairs of points: its `x` goes from 0 to 1 along
    /// them, and its `y` from the first of each pair to the second.
    pub fn belt(&mut self, dab: Dab, edges: &[[Vec3; 2]]) {
        let last = edges.len().saturating_sub(1) as f32;
        for (index, pair) in edges.windows(2).enumerate() {
            let ([inner, outer], [next_inner, next_outer]) = (pair[0], pair[1]);
            if !self.sees(outer, inner.distance(outer) + outer.distance(next_outer)) {
                continue;
            }
            let (x, next_x) = (index as f32 / last, (index + 1) as f32 / last);
            self.quad(
                &dab,
                [
                    (inner, Vec2::new(x, -1.0)),
                    (next_inner, Vec2::new(next_x, -1.0)),
                    (next_outer, Vec2::new(next_x, 1.0)),
                    (outer, Vec2::new(x, 1.0)),
                ],
            );
        }
    }

    /// A solid piece. `shine` and `gone` go from 0 to 1, but a stone that burns
    /// inside has a `shine` of [`MOLTEN`].
    pub fn solid(&mut self, form: Form, look: Look, place: Transform, shine: f32, gone: f32) {
        let corners = self.forms.of(form);
        let is_full = self.chips.places.len() + corners.len() > MOST_CORNERS;
        if is_full || gone >= 1.0 || !self.sees(place.translation, place.scale.max_element() * 1.5)
        {
            return;
        }
        let own = tones(look);
        let matrix = place.to_matrix();
        for corner in corners {
            let color = corner.look.map_or_else(
                || own.at(corner.tone),
                |other| tones(other).at(corner.tone * 0.8),
            );
            let normal = place.rotation * (corner.normal / place.scale);
            // What is made of something else does not shine.
            let shine = if corner.look.is_some() { 0.0 } else { shine };
            self.chips
                .places
                .push(matrix.transform_point3(corner.at).to_array());
            self.chips
                .normals
                .push(normal.normalize_or(Vec3::Y).to_array());
            self.chips.uvs.push([shine, gone]);
            self.chips
                .colors
                .push(color.extend(corner.place).to_array());
            self.chips.rests.push((corner.at * place.scale).to_array());
        }
    }

    fn clear(&mut self) {
        self.places.clear();
        self.uvs.clear();
        self.brushes.clear();
        self.tones.clear();
        self.nearness.clear();
        self.chips = Chipped::default();
        self.pools.clear();
        self.is_hostile = false;
    }

    /// What is behind is painted first.
    fn take_strokes(&mut self) -> Option<Mesh> {
        if self.nearness.is_empty() {
            return None;
        }
        let mut order: Vec<u32> = (0..self.nearness.len() as u32).collect();
        let nearness = &self.nearness;
        order.sort_unstable_by(|a, b| nearness[*a as usize].total_cmp(&nearness[*b as usize]));
        let indices = order
            .into_iter()
            .flat_map(|quad| [0, 1, 2, 0, 2, 3].map(|corner| quad * 4 + corner))
            .collect();
        self.nearness.clear();
        Some(
            Mesh::new(
                PrimitiveTopology::TriangleList,
                RenderAssetUsages::RENDER_WORLD,
            )
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, std::mem::take(&mut self.places))
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, std::mem::take(&mut self.uvs))
            .with_inserted_attribute(BRUSH, std::mem::take(&mut self.brushes))
            .with_inserted_attribute(TONE, std::mem::take(&mut self.tones))
            .with_inserted_indices(Indices::U32(indices)),
        )
    }

    fn take_chips(&mut self) -> Option<Mesh> {
        let chips = std::mem::take(&mut self.chips);
        if chips.places.is_empty() {
            return None;
        }
        Some(
            Mesh::new(
                PrimitiveTopology::TriangleList,
                RenderAssetUsages::RENDER_WORLD,
            )
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, chips.places)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, chips.normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, chips.uvs)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, chips.colors)
            .with_inserted_attribute(REST, chips.rests),
        )
    }
}

/// The two meshes with everything on them.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum Layer {
    Strokes,
    Chips,
}

pub struct SceneEffectsPlugin;

impl Plugin for SceneEffectsPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            MaterialPlugin::<StrokePaint>::default(),
            MaterialPlugin::<ChipPaint>::default(),
        ))
        .init_resource::<Canvas>()
        .add_systems(OnEnter(AppState::Playing), hang)
        .add_systems(
            Update,
            (
                look.in_set(DrawSet::Place).after(super::follow_flat_camera),
                (show, spread.before(super::ground::send_marks))
                    .after(DrawSet::Effects)
                    .run_if(in_state(AppState::Playing)),
            ),
        );
    }
}

fn hang(
    mut commands: Commands,
    mut canvas: ResMut<Canvas>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut strokes: ResMut<Assets<StrokePaint>>,
    mut chips: ResMut<Assets<ChipPaint>>,
) {
    canvas.clear();
    // Seen from the first frame, not to stop the game at the first spell: both
    // start with something too small to be noticed.
    canvas.face(
        Dab::new(Stroke::Disc, Look::Dark).alpha(0.01),
        Vec3::ZERO,
        Vec2::splat(0.001),
        0.0,
    );
    let speck = Transform::from_scale(Vec3::splat(0.001));
    canvas.solid(Form::Rock, Look::Dark, speck, 0.0, 0.0);
    let first = canvas.take_strokes().zip(canvas.take_chips());
    let Some((stroke, chip)) = first else {
        return;
    };
    commands.spawn((
        Layer::Strokes,
        Mesh3d(meshes.add(stroke)),
        MeshMaterial3d(strokes.add(StrokePaint::new(&mut images))),
        // The meshes change in every frame, their old bounds would hide them.
        NoFrustumCulling,
        DespawnOnExit(AppState::Playing),
    ));
    commands.spawn((
        Layer::Chips,
        Mesh3d(meshes.add(chip)),
        MeshMaterial3d(chips.add(ChipPaint::default())),
        NoFrustumCulling,
        DespawnOnExit(AppState::Playing),
    ));
}

/// Starts a new frame.
fn look(mut canvas: ResMut<Canvas>, lens: Res<Lens>) {
    canvas.clear();
    canvas.sight = Some(*lens);
}

/// Gives to the ground what covers it, under all the lines that tell something.
fn spread(mut canvas: ResMut<Canvas>, mut marks: ResMut<Marks>) {
    marks.0.splice(0..0, canvas.pools.drain(..));
}

fn show(
    mut canvas: ResMut<Canvas>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut layers: Query<(&Layer, &Mesh3d, &mut Visibility)>,
) {
    for (layer, handle, mut visibility) in &mut layers {
        let mesh = match layer {
            Layer::Strokes => canvas.take_strokes(),
            Layer::Chips => canvas.take_chips(),
        };
        visibility.set_if_neq(if mesh.is_some() {
            Visibility::Visible
        } else {
            Visibility::Hidden
        });
        if let Some(mesh) = mesh {
            // The handle is alive, so its place in the assets is there.
            let _ = meshes.insert(&handle.0, mesh);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dab() -> Dab {
        Dab::new(Stroke::Disc, Look::Fire)
    }

    #[test]
    fn a_blade_goes_out_by_getting_thinner() {
        let (cut, left) = Dab::new(Stroke::Cut, Look::Fire).alpha(0.4).thinned();
        assert_eq!((cut.alpha, left), (1.0, 0.4));
        let (gone, _) = Dab::new(Stroke::Cut, Look::Fire).alpha(0.0).thinned();
        assert_eq!(gone.alpha, 0.0, "nothing is painted");
        let (light, left) = Dab::new(Stroke::Light, Look::Fire).alpha(0.4).thinned();
        assert_eq!((light.alpha, left), (0.4, 1.0));
    }

    #[test]
    fn what_is_far_from_the_screen_is_not_painted() {
        let mut canvas = Canvas {
            sight: Some(Lens::aimed(
                Vec2::ZERO,
                0.0,
                Vec2::new(20.0, 12.0) * crate::render::scene::PIXELS,
            )),
            ..default()
        };
        canvas.face(dab(), across() * 30.0, Vec2::ONE, 0.0);
        canvas.solid(
            Form::Rock,
            Look::Stone,
            Transform::from_translation(upwards() * 20.0),
            0.0,
            0.0,
        );
        assert_eq!((canvas.strokes(), canvas.corners()), (0, 0));
        canvas.face(dab(), across() * 9.0, Vec2::ONE, 0.0);
        assert_eq!(canvas.strokes(), 1);
    }

    #[test]
    fn what_is_behind_is_painted_first() {
        let mut canvas = Canvas::default();
        let towards = -view_direction();
        for near in [2.0, -1.0, 0.5] {
            canvas.face(dab(), towards * near, Vec2::ONE, 0.0);
        }
        let mesh = canvas.take_strokes().unwrap();
        let Some(Indices::U32(indices)) = mesh.indices() else {
            panic!("there are indices");
        };
        let order: Vec<u32> = indices.iter().step_by(6).map(|index| index / 4).collect();
        assert_eq!(order, [1, 2, 0]);
        assert!(canvas.take_strokes().is_none(), "nothing is painted twice");
    }

    #[test]
    fn a_crowded_frame_has_a_limit() {
        let mut canvas = Canvas::default();
        for _ in 0..MOST_STROKES + 50 {
            canvas.face(dab(), Vec3::ZERO, Vec2::ONE, 0.0);
        }
        assert_eq!(canvas.strokes(), MOST_STROKES);
    }

    #[test]
    fn a_face_is_as_large_on_the_screen_as_it_says() {
        assert!(across().dot(upwards()).abs() < 1e-6);
        assert!(upwards().is_normalized() && upwards().y > 0.0);
        assert!(upwards().dot(view_direction()).abs() < 1e-6);
    }
}
