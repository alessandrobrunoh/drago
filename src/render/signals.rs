//! Areas drawn on the ground: aiming preview, enemy warnings, spells still
//! active. They come from the same [`Area`] that decides who gets hit.

use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    sprite_render::AlphaMode2d,
};

use super::{DrawSet, Drawn};
use crate::{
    actors::{
        Faction, Player,
        dragon::{DragonPhase, DragonState},
        player::Order,
    },
    combat::{
        cast::{ActiveSpell, Aim, Casting, CombatEvent, LockedAim, lock_aim, step_area},
        damage::Dead,
        definition::{Look, Shape, SpellDef, Targeting},
        shapes::Area,
    },
    config::{DRAGON_RESPAWN, DRAGON_WARNING},
    input::{Aiming, Pointer},
    state::AppState,
    world::{
        grid::Map,
        iso::{LAYER_GROUND_SIGNAL, to_screen},
    },
};

const DANGER: LinearRgba = LinearRgba::new(0.86, 0.06, 0.03, 1.0);
const PREVIEW: LinearRgba = LinearRgba::new(0.35, 0.72, 1.0, 1.0);
const TARGET: LinearRgba = LinearRgba::new(1.0, 0.3, 0.12, 1.0);
const OUT_OF_RANGE: LinearRgba = LinearRgba::new(0.45, 0.45, 0.5, 1.0);
/// Seconds of light left on an area after a hit.
const FLASH: f32 = 0.22;
/// Radius of the ring under a single target.
const RING: f32 = 0.62;

pub fn look_color(look: Look) -> LinearRgba {
    match look {
        Look::Slash => LinearRgba::new(0.8, 0.85, 1.0, 1.0),
        Look::Arrow => LinearRgba::new(0.75, 0.62, 0.35, 1.0),
        Look::Light => LinearRgba::new(1.0, 0.75, 0.2, 1.0),
        Look::Fire => LinearRgba::new(1.0, 0.25, 0.03, 1.0),
        Look::Frost => LinearRgba::new(0.15, 0.6, 1.0, 1.0),
        Look::Dark => LinearRgba::new(0.35, 0.05, 0.6, 1.0),
        Look::Stone => LinearRgba::new(0.4, 0.36, 0.33, 1.0),
        Look::Rage => LinearRgba::new(1.0, 0.12, 0.08, 1.0),
    }
}

/// One area to draw in this frame.
struct Signal {
    area: Area,
    color: LinearRgba,
    /// Opacity of the inside and of the border.
    fill: f32,
    border: f32,
    /// Part already filled, growing until the hit.
    progress: f32,
}

/// Areas just hit, which shine for an instant.
#[derive(Resource, Default)]
struct Flashes(Vec<(Area, LinearRgba, f32)>);

#[derive(Component)]
struct SignalMesh;

pub struct SignalsPlugin;

impl Plugin for SignalsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Flashes>()
            .add_systems(OnEnter(AppState::Playing), spawn_mesh)
            .add_systems(
                Update,
                (collect_flashes, draw_signals)
                    .chain()
                    .in_set(DrawSet::Effects),
            );
    }
}

fn spawn_mesh(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn((
        SignalMesh,
        Mesh2d(meshes.add(Rows::default().into_mesh())),
        MeshMaterial2d(materials.add(ColorMaterial {
            alpha_mode: AlphaMode2d::Blend,
            ..default()
        })),
        Transform::from_xyz(0.0, 0.0, LAYER_GROUND_SIGNAL),
        // The mesh changes in every frame, its old bounds would hide it.
        NoFrustumCulling,
        DespawnOnExit(AppState::Playing),
    ));
}

fn collect_flashes(
    time: Res<Time>,
    mut events: MessageReader<CombatEvent>,
    mut flashes: ResMut<Flashes>,
) {
    for (_, _, left) in &mut flashes.0 {
        *left -= time.delta_secs();
    }
    flashes.0.retain(|(_, _, left)| *left > 0.0);
    for event in events.read() {
        if let CombatEvent::Step { spell, area, .. } = event
            && area.shape != Shape::Unit
        {
            let color = look_color(spell.def().look);
            flashes.0.push((*area, color, FLASH));
        }
    }
}

type Casters<'w, 's> =
    Query<'w, 's, (&'static Casting, &'static Faction, &'static Drawn), Without<Dead>>;

fn draw_signals(
    map: Res<Map>,
    dragon: Res<DragonState>,
    flashes: Res<Flashes>,
    aiming: Res<Aiming>,
    pointer: Res<Pointer>,
    player: Single<(&Drawn, &Order), With<Player>>,
    casters: Casters,
    spells: Query<&ActiveSpell>,
    characters: Query<(&Drawn, &Faction)>,
    mesh: Single<&Mesh2d, With<SignalMesh>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let mut signals = Vec::new();
    let unit_at = |aim: &LockedAim| {
        aim.unit
            .and_then(|unit| characters.get(unit).ok())
            .map_or(aim.point, |(drawn, _)| drawn.0)
    };

    if dragon.phase == DragonPhase::Warning {
        let left = DRAGON_RESPAWN - dragon.since_death;
        signals.push(Signal {
            area: circle(map.arena.center, 3.0),
            color: DANGER,
            fill: 0.2,
            border: 0.9,
            progress: 1.0 - left / (DRAGON_RESPAWN - DRAGON_WARNING),
        });
    }
    let (player, order) = *player;
    if let Order::Attack(enemy) = *order
        && let Ok((drawn, _)) = characters.get(enemy)
    {
        signals.push(Signal {
            area: circle(drawn.0, RING),
            color: TARGET,
            fill: 0.0,
            border: 0.8,
            progress: 0.0,
        });
    }
    for (casting, faction, drawn) in &casters {
        let def = casting.spell.def();
        let coming = Coming {
            def,
            aim: &casting.aim,
            caster: drawn.0,
            unit: unit_at(&casting.aim),
            next_step: 0,
            elapsed: casting.elapsed - def.cast_time,
        };
        coming.add(&mut signals, *faction, true);
    }
    for active in &spells {
        let Ok((caster, faction)) = characters.get(active.caster) else {
            continue;
        };
        let coming = Coming {
            def: active.spell.def(),
            aim: &active.aim,
            caster: caster.0,
            unit: unit_at(&active.aim),
            next_step: active.next_step,
            elapsed: active.elapsed,
        };
        coming.add(&mut signals, *faction, false);
    }
    for &(area, color, left) in &flashes.0 {
        let strength = left / FLASH;
        signals.push(Signal {
            area,
            color,
            fill: 0.3 * strength,
            border: 0.6 * strength,
            progress: 0.0,
        });
    }
    if let (Some(spell), Some(ground)) = (aiming.0, pointer.ground) {
        let unit = pointer
            .unit(spell.def().targeting)
            .and_then(|unit| characters.get(unit).ok())
            .map(|(drawn, _)| drawn.0);
        add_preview(&mut signals, spell.def(), player.0, ground, unit);
    }

    let mut rows = Rows::default();
    for signal in &signals {
        rows.push(signal);
    }
    let _ = meshes.insert(&mesh.0, rows.into_mesh());
}

fn circle(center: Vec2, radius: f32) -> Area {
    Area {
        shape: Shape::Circle { radius },
        origin: center,
        direction: Vec2::X,
    }
}

/// A spell being cast or still running, with the steps it has left.
struct Coming<'a> {
    def: &'static SpellDef,
    aim: &'a LockedAim,
    caster: Vec2,
    unit: Vec2,
    next_step: usize,
    /// Seconds from the end of the cast, negative while casting.
    elapsed: f32,
}

impl Coming<'_> {
    /// Adds each different area once: steps repeated in the same place overlap.
    fn add(&self, signals: &mut Vec<Signal>, faction: Faction, is_casting: bool) {
        let color = match faction {
            Faction::Enemies => DANGER,
            Faction::Player => look_color(self.def.look),
        };
        let strength = match faction {
            Faction::Enemies => 1.0,
            Faction::Player => 0.55,
        };
        let mut seen: Vec<Area> = Vec::new();
        for step in &self.def.steps[self.next_step.min(self.def.steps.len())..] {
            let mut area = step_area(self.def, step, self.aim, self.caster, self.unit);
            if area.shape == Shape::Unit {
                area.shape = Shape::Circle { radius: RING };
            }
            if seen.contains(&area) {
                continue;
            }
            seen.push(area);
            let total = self.def.cast_time + step.at;
            let progress = 1.0 - (step.at - self.elapsed) / total.max(0.01);
            // An area already hit once stays lit until its last step.
            let is_repeated = !is_casting && self.next_step > 0;
            signals.push(Signal {
                area,
                color,
                fill: 0.16 * strength,
                border: 0.85 * strength,
                progress: if is_repeated && step.offset == (0.0, 0.0) {
                    0.0
                } else {
                    progress.clamp(0.0, 1.0) * strength
                },
            });
        }
    }
}

/// Range and area of the spell being aimed.
fn add_preview(
    signals: &mut Vec<Signal>,
    def: &SpellDef,
    from: Vec2,
    mouse: Vec2,
    unit: Option<Vec2>,
) {
    if def.range > 0.0 && def.targeting != Targeting::Direction {
        signals.push(Signal {
            area: circle(from, def.range),
            color: PREVIEW,
            fill: 0.05,
            border: 0.4,
            progress: 0.0,
        });
    }
    if let Targeting::Unit(_) = def.targeting {
        let (center, color) = match unit {
            Some(center) => (center, PREVIEW),
            None => (mouse, OUT_OF_RANGE),
        };
        signals.push(Signal {
            area: circle(center, RING),
            color,
            fill: 0.3,
            border: 1.0,
            progress: 0.0,
        });
        return;
    }
    let aim = lock_aim(
        def,
        from,
        Vec2::X,
        Aim {
            point: mouse,
            unit: None,
        },
    );
    let mut seen: Vec<Area> = Vec::new();
    for step in def.steps {
        let area = step_area(def, step, &aim, from, from);
        if !seen.contains(&area) {
            seen.push(area);
            signals.push(Signal {
                area,
                color: PREVIEW,
                fill: 0.26,
                border: 0.95,
                progress: 0.0,
            });
        }
    }
}

/// Shapes drawn as rows of whole art pixels, like the rest of the picture.
#[derive(Default)]
struct Rows {
    positions: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl Rows {
    fn push(&mut self, signal: &Signal) {
        let (top, spans) = spans(&signal.area);
        for (index, &(from, to)) in spans.iter().enumerate() {
            let y = top - index as f32;
            let color = |alpha: f32| signal.color.with_alpha(alpha).to_f32_array();
            // Inside is what also belongs to the rows above and below.
            let near = |shift: isize| {
                index
                    .checked_add_signed(shift)
                    .and_then(|index| spans.get(index))
            };
            let inside = match (near(-1), near(1)) {
                (Some(above), Some(below)) => {
                    let start = from.max(above.0).max(below.0) + 1.0;
                    let end = to.min(above.1).min(below.1) - 1.0;
                    (start < end).then_some((start, end))
                }
                _ => None,
            };
            let border = color(signal.border);
            match inside {
                Some((start, end)) => {
                    self.block(from, start, y, border);
                    self.block(start, end, y, color(signal.fill));
                    self.block(end, to, y, border);
                }
                None => self.block(from, to, y, border),
            }
        }
        if signal.progress > 0.02 {
            let (top, spans) = self::spans(&grown(signal.area, signal.progress));
            let color = signal.color.with_alpha(0.28).to_f32_array();
            for (index, &(from, to)) in spans.iter().enumerate() {
                self.block(from, to, top - index as f32, color);
            }
        }
    }

    fn block(&mut self, from: f32, to: f32, top: f32, color: [f32; 4]) {
        if to <= from {
            return;
        }
        let first = self.positions.len() as u32;
        self.positions.extend([
            [from, top, 0.0],
            [to, top, 0.0],
            [to, top - 1.0, 0.0],
            [from, top - 1.0, 0.0],
        ]);
        self.colors.extend([color; 4]);
        self.indices
            .extend([0, 3, 2, 0, 2, 1].map(|corner| first + corner));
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
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        .with_inserted_indices(Indices::U32(self.indices))
    }
}

/// The same area at a part of its size.
fn grown(area: Area, part: f32) -> Area {
    let shape = match area.shape {
        Shape::Unit => Shape::Unit,
        Shape::Circle { radius } => Shape::Circle {
            radius: radius * part,
        },
        Shape::Cone { length, angle } => Shape::Cone {
            length: length * part,
            angle,
        },
        Shape::Line { length, width } => Shape::Line {
            length: length * part,
            width,
        },
    };
    Area { shape, ..area }
}

/// First row and horizontal extent of every row of an area on the screen.
/// It relies on the outline being convex.
fn spans(area: &Area) -> (f32, Vec<(f32, f32)>) {
    let points: Vec<Vec2> = area.outline().into_iter().map(to_screen).collect();
    let Some(first) = points.first() else {
        return (0.0, Vec::new());
    };
    let (low, high) = points
        .iter()
        .fold((first.y, first.y), |(low, high), point| {
            (low.min(point.y), high.max(point.y))
        });
    let (top, bottom) = (high.round(), low.round());
    let rows = (0..(top - bottom) as usize)
        .map(|row| {
            let y = top - row as f32 - 0.5;
            let mut span = (f32::MAX, f32::MIN);
            for (index, a) in points.iter().enumerate() {
                let b = &points[(index + 1) % points.len()];
                if (a.y <= y) != (b.y <= y) {
                    let x = a.x + (b.x - a.x) * (y - a.y) / (b.y - a.y);
                    span = (span.0.min(x), span.1.max(x));
                }
            }
            if span.0 > span.1 {
                (0.0, 0.0)
            } else {
                (span.0.round(), span.1.round())
            }
        })
        .collect();
    (top, rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_circle_on_the_ground_is_twice_as_wide_as_tall() {
        let (_, rows) = spans(&circle(Vec2::splat(20.0), 3.0));
        let width = rows.iter().map(|(from, to)| to - from).fold(0.0, f32::max);
        let ratio = width / rows.len() as f32;
        assert!((ratio - 2.0).abs() < 0.05, "{ratio}");
    }

    #[test]
    fn rows_match_the_area_that_hits() {
        let area = Area {
            shape: Shape::Cone {
                length: 6.0,
                angle: 60.0,
            },
            origin: Vec2::splat(20.0),
            direction: Vec2::X,
        };
        let (top, rows) = spans(&area);
        for (index, (from, to)) in rows.into_iter().enumerate() {
            if to - from < 4.0 {
                continue;
            }
            let y = top - index as f32 - 0.5;
            let middle = crate::world::iso::to_ground(Vec2::new((from + to) / 2.0, y));
            assert!(area.touches(middle, 0.05));
        }
    }
}
