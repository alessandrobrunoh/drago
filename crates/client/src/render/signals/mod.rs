//! Areas drawn on the ground: aiming preview, enemy warnings, spells still
//! active. They come from the same [`Area`] that decides who gets hit.

mod rows;
#[cfg(test)]
mod tests;
mod warnings;

use bevy::{camera::visibility::NoFrustumCulling, prelude::*, sprite_render::AlphaMode2d};

use super::{DrawSet, Drawn};
use crate::{
    actors::{
        ActorKind, Allegiance,
        dragon::{DragonPhase, DragonState},
        player::Order,
        side_of,
    },
    battle::Battle,
    combat::{
        cast::{ActiveSpell, Casting, CombatEvent, LockedAim},
        damage::Dead,
        definition::{Look, Shape, Side},
        shapes::Area,
    },
    config::{DRAGON_RESPAWN, DRAGON_WARNING, MOUNT_RANGE},
    input::{Aiming, Pointer},
    mounts::Near,
    online::LocalPlayer,
    selection::Selection,
    state::AppState,
    world::{grid::Map, island::is_in_the_sky, iso::LAYER_GROUND_SIGNAL},
};
use rows::Rows;
use warnings::{
    Coming, DANGER, RING, SELECTED, TARGET, WAITING, add_battlefield, add_preview, circle,
};

/// Seconds of light left on an area after a hit.
const FLASH: f32 = 0.22;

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
    map: Res<Map>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn((
        SignalMesh,
        Mesh2d(meshes.add(Rows::new(&map).into_mesh())),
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

type Casters<'w, 's> = Query<'w, 's, (Entity, &'static Casting, &'static Drawn), Without<Dead>>;

fn draw_signals(
    (map, dragon, battle): (Res<Map>, Res<DragonState>, Res<Battle>),
    flashes: Res<Flashes>,
    (aiming, pointer, selection): (Res<Aiming>, Res<Pointer>, Res<Selection>),
    player: Single<(Allegiance, &Drawn, Option<&Order>, Option<&Near>), With<LocalPlayer>>,
    casters: Casters,
    spells: Query<&ActiveSpell>,
    characters: Query<&Drawn>,
    bodies: Query<(&Drawn, &ActorKind)>,
    stances: Query<Allegiance>,
    mesh: Single<&Mesh2d, With<SignalMesh>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let (me, my_place, order, near) = *player;
    let is_friend = |caster: Entity| {
        stances
            .get(caster)
            .is_ok_and(|other| side_of(me.into(), other.into()) == Side::Allied)
    };
    let mut signals = Vec::new();
    if is_in_the_sky(my_place.0) {
        add_battlefield(&mut signals, &battle);
    }
    // Out of here the animal goes away.
    if let Some(near) = near {
        signals.push(Signal {
            area: circle(near.0, MOUNT_RANGE),
            color: WAITING,
            fill: 0.0,
            border: 0.5,
            progress: 0.0,
        });
    }
    let unit_at = |aim: &LockedAim| {
        aim.unit
            .and_then(|unit| characters.get(unit).ok())
            .map_or(aim.point, |drawn| drawn.0)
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
    let mut add_ring = |around: Option<Entity>, color: LinearRgba, border: f32| {
        if let Some((drawn, kind)) = around.and_then(|entity| bodies.get(entity).ok()) {
            signals.push(Signal {
                area: circle(drawn.0, RING.max(kind.def().radius)),
                color,
                fill: 0.0,
                border,
                progress: 0.0,
            });
        }
    };
    let target = match order {
        Some(&Order::Attack(enemy)) => Some(enemy),
        _ => None,
    };
    add_ring(target, TARGET, 0.8);
    add_ring(selection.0.filter(|_| selection.0 != target), SELECTED, 0.7);
    for (caster, casting, drawn) in &casters {
        let def = casting.spell.def();
        let coming = Coming {
            def,
            aim: &casting.aim,
            caster: drawn.0,
            unit: unit_at(&casting.aim),
            next_step: 0,
            elapsed: casting.elapsed - def.cast_time,
        };
        coming.add(&mut signals, is_friend(caster), true);
    }
    for active in &spells {
        let Ok(caster) = characters.get(active.caster) else {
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
        coming.add(&mut signals, is_friend(active.caster), false);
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
            .map(|drawn| drawn.0);
        add_preview(&mut signals, spell.def(), my_place.0, ground, unit);
    }

    let mut rows = Rows::new(&map);
    for signal in &signals {
        rows.push(signal);
    }
    let _ = meshes.insert(&mesh.0, rows.into_mesh());
}
