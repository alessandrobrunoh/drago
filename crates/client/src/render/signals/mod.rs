//! Areas drawn on the ground: aiming preview, enemy warnings, spells still
//! active. They come from the same [`Area`] that decides who gets hit.

mod rows;
mod siege;
#[cfg(test)]
mod tests;
mod warnings;

use bevy::{camera::visibility::NoFrustumCulling, prelude::*, sprite_render::AlphaMode2d};

use super::{
    DrawSet, Drawn,
    atlas::{rune_color, takes_rune},
    dungeons::Unseen,
    scene::{
        ground::{Mark, Marks},
        lens::Lens,
    },
    sprites::aura_color,
};
use crate::{
    actors::{
        ActorKind, Allegiance, Facing,
        dragon::{DragonPhase, DragonState},
        player::Order,
        side_of,
    },
    battle::Battle,
    combat::{
        cast::{ActiveSpell, Casting, Channeling, CombatEvent, LockedAim},
        damage::Dead,
        definition::{Look, Shape, Side, Trigger},
        shapes::Area,
        spells::SpellId,
        status::Statuses,
    },
    config::{DRAGON_RESPAWN, DRAGON_WARNING, MOUNT_RANGE},
    input::{Aiming, Anchor, Pointer},
    items::{catalog::Rune, inventory::Inventory},
    mounts::{Near, Riding},
    net::TRAP_SIGHT,
    online::LocalPlayer,
    selection::Selection,
    state::AppState,
    world::{grid::Map, island::is_in_the_sky, iso::LAYER_LABEL},
};
use rows::Rows;
use warnings::{
    Coming, DANGER, RING, SELECTED, TARGET, WAITING, add_battlefield, add_preview, add_safe_zone,
    circle, zone_color,
};

/// Seconds of light left on an area after a hit.
const FLASH: f32 = 0.22;
/// Inside the area of a runic weapon that has no rune.
const PLAIN: LinearRgba = LinearRgba::new(0.4, 0.4, 0.46, 1.0);
/// The areas of the holy rune.
const GOLD: LinearRgba = LinearRgba::new(1.0, 0.55, 0.12, 1.0);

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
        Look::Leaf => LinearRgba::new(0.2, 0.75, 0.15, 1.0),
        Look::Arcane => LinearRgba::new(0.38, 0.15, 1.0, 1.0),
    }
}

/// The color of what a spell leaves on the ground: with a rune, that of the rune.
fn spell_color(spell: SpellId, rune: Option<Rune>) -> LinearRgba {
    match rune {
        _ if !takes_rune(spell) => look_color(spell.def().look),
        // The yellow of its icon would turn green on the grass.
        Some(Rune::Holy) => GOLD,
        Some(rune) => rune_color(rune).into(),
        None => PLAIN,
    }
}

/// One area to draw in this frame.
struct Signal {
    area: Area,
    color: LinearRgba,
    /// Color of the inside, when it says something else than the border.
    inside: Option<LinearRgba>,
    /// Opacity of the inside and of the border.
    fill: f32,
    border: f32,
    /// Part already filled, growing until the hit.
    progress: f32,
}

impl Signal {
    fn mark(&self) -> Mark {
        Mark {
            area: self.area,
            border: self.color.with_alpha(self.border),
            inside: self.inside.unwrap_or(self.color).with_alpha(self.fill),
            progress: self.progress,
            matter: None,
        }
    }
}

/// Areas just hit, which shine for an instant.
#[derive(Resource, Default)]
struct Flashes(Vec<(Area, LinearRgba, f32)>);

/// The bars of the spells being cast.
#[derive(Component)]
struct BarMesh;

struct Bar {
    fraction: f32,
    color: LinearRgba,
    border: LinearRgba,
}

impl Bar {
    fn cast(casting: &Casting) -> Self {
        Self::new(
            casting.progress(),
            LinearRgba::new(1.0, 0.62, 0.12, 1.0),
            casting.spell.runic_def(casting.rune).interruptible,
        )
    }

    fn channel(channel: &Channeling) -> Self {
        Self::new(
            channel.left(),
            LinearRgba::new(0.1, 0.85, 0.95, 1.0),
            channel.spell.runic_def(channel.rune).interruptible,
        )
    }

    fn new(fraction: f32, color: LinearRgba, interruptible: bool) -> Self {
        Self {
            fraction,
            color,
            border: if interruptible {
                LinearRgba::BLACK
            } else {
                LinearRgba::new(0.55, 0.55, 0.55, 1.0)
            },
        }
    }
}

pub struct SignalsPlugin;

impl Plugin for SignalsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Flashes>()
            .add_systems(OnEnter(AppState::Playing), spawn_mesh)
            .add_systems(
                Update,
                (collect_flashes, draw_auras, draw_signals)
                    .chain()
                    .in_set(DrawSet::Effects),
            );
    }
}

fn spawn_mesh(
    mut commands: Commands,
    map: Res<Map>,
    lens: Res<Lens>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let material = materials.add(ColorMaterial {
        alpha_mode: AlphaMode2d::Blend,
        ..default()
    });
    commands.spawn((
        BarMesh,
        Mesh2d(meshes.add(Rows::new(&map, &lens).into_mesh())),
        MeshMaterial2d(material),
        Transform::from_xyz(0.0, 0.0, LAYER_LABEL),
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
        if let CombatEvent::Step {
            spell, rune, area, ..
        } = event
            && !matches!(area.shape, Shape::Unit | Shape::Contact)
            // A defence is already lit for as long as it lasts.
            && zone_color(spell.def()).is_none()
        {
            let color = spell_color(*spell, *rune);
            flashes.0.push((*area, color, FLASH));
        }
    }
}

type Casters<'w, 's> = Query<'w, 's, (Entity, &'static Casting, &'static Drawn), Without<Dead>>;

fn draw_signals(
    (map, lens, dragon, battle): (Res<Map>, Res<Lens>, Res<DragonState>, Res<Battle>),
    flashes: Res<Flashes>,
    (aiming, anchor, pointer, selection): (Res<Aiming>, Res<Anchor>, Res<Pointer>, Res<Selection>),
    player: Single<
        (
            Allegiance,
            &Drawn,
            Option<&Order>,
            Option<&Near>,
            Option<&Facing>,
            &Inventory,
            Has<Riding>,
        ),
        With<LocalPlayer>,
    >,
    casters: Casters,
    channels: Query<(&Channeling, &Drawn), Without<Dead>>,
    spells: Query<&ActiveSpell>,
    characters: Query<&Drawn>,
    bodies: Query<(&Drawn, &ActorKind)>,
    stances: Query<Allegiance>,
    layer: Single<&Mesh2d, With<BarMesh>>,
    (mut meshes, mut marks): (ResMut<Assets<Mesh>>, ResMut<Marks>),
    siege: siege::Siege,
) {
    let (me, my_place, order, near, facing, inventory, is_riding) = *player;
    let is_friend = |caster: Entity| {
        stances
            .get(caster)
            .is_ok_and(|other| side_of(me.into(), other.into()) == Side::Allied)
    };
    let mut signals = Vec::new();
    if is_in_the_sky(my_place.0) {
        add_battlefield(&mut signals, &battle);
    } else {
        add_safe_zone(&mut signals, &map, my_place.0);
        siege.add(&map, &mut signals);
    }
    // Out of here the animal goes away.
    if let Some(near) = near {
        signals.push(Signal {
            area: circle(near.0, MOUNT_RANGE),
            color: WAITING,
            inside: None,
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
            inside: None,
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
                inside: None,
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
    let mut bars = Rows::new(&map, &lens);
    for (channel, drawn) in &channels {
        bars.bar(drawn.0, Bar::channel(channel));
    }
    for (caster, casting, drawn) in &casters {
        bars.bar(drawn.0, Bar::cast(casting));
        let def = casting.spell.runic_def(casting.rune);
        // Enemies are not warned of where a trap is about to be hidden.
        if matches!(def.trigger, Trigger::FirstEligible { .. })
            && !is_friend(caster)
            && my_place.0.distance(casting.aim.point) > TRAP_SIGHT
        {
            continue;
        }
        let coming = Coming {
            def,
            rune: takes_rune(casting.spell).then(|| spell_color(casting.spell, casting.rune)),
            aim: &casting.aim,
            caster: drawn.0,
            unit: unit_at(&casting.aim),
            next_step: 0,
            elapsed: casting.elapsed - def.cast_time,
            arrival: None,
        };
        coming.add(&mut signals, is_friend(caster), true);
    }
    for active in &spells {
        let Ok(caster) = characters.get(active.caster) else {
            continue;
        };
        let coming = Coming {
            def: active.spell.runic_def(active.rune),
            rune: takes_rune(active.spell).then(|| spell_color(active.spell, active.rune)),
            aim: &active.aim,
            caster: caster.0,
            unit: unit_at(&active.aim),
            next_step: active.next_step,
            elapsed: active.elapsed,
            arrival: None,
        };
        coming.add(&mut signals, is_friend(active.caster), false);
    }
    for &(area, color, left) in &flashes.0 {
        let strength = left / FLASH;
        signals.push(Signal {
            area,
            color,
            inside: None,
            fill: 0.3 * strength,
            border: 0.6 * strength,
            progress: 0.0,
        });
    }
    if let (Some(spell), Some(ground)) = (aiming.0, pointer.ground) {
        let def = spell.runic_def(inventory.weapon_rune(is_riding));
        let aim = pointer.aim(def).ok();
        let point = aim.map_or(ground, |aim| aim.point);
        let unit = aim
            .and_then(|aim| aim.unit)
            .and_then(|unit| characters.get(unit).ok())
            .map(|drawn| drawn.0);
        let jumper = facing.map(|facing| (&*map, facing.0));
        add_preview(&mut signals, def, my_place.0, point, unit, anchor.0, jumper);
    }

    marks.0.extend(signals.iter().map(Signal::mark));
    let _ = meshes.insert(&layer.0, bars.into_mesh());
}

/// What a character is under the effect of, around their feet.
fn draw_auras(
    bodies: Query<(&Drawn, &Statuses), (Without<Dead>, Without<Unseen>)>,
    mut marks: ResMut<Marks>,
) {
    const AURA: f32 = 0.55;
    for (drawn, statuses) in &bodies {
        if let Some(color) = aura_color(statuses) {
            marks.0.push(Mark {
                area: circle(drawn.0, AURA),
                // Only a light under the feet: a ring says who somebody is.
                border: color.with_alpha(0.0),
                inside: color.with_alpha(0.4),
                progress: 0.0,
                matter: None,
            });
        }
    }
}
