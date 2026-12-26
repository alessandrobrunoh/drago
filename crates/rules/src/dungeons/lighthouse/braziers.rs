//! The braziers: fixtures that people light and put out with a click, even in the
//! middle of a fight. Taking a blow does not stop who is at it: walking, casting,
//! a stun and a shove do.

use bevy::prelude::*;
use bevy_replicon::prelude::Replicated;
use drago_content::DungeonId;

use super::super::{Belongs, Dungeon, Fixture, Phase, Storey, Used, Using};
use crate::{
    actors::{Mover, Position, player::Order},
    state::AppState,
    world::grid::tile_center,
};

/// Letter of the braziers in the map: the stone that holds them is furniture.
const BRAZIER: char = '5';

/// Seconds since a brazier was lit. Only the lit ones have it.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct Flame(pub f32);

/// The brazier at the arrival of a floor. The enemies leave it alone, so that who
/// comes in always has a light to go back to.
#[derive(Component, Clone, Copy, Debug)]
pub struct Beacon;

/// Lights a brazier or puts it out.
pub(super) fn switch(
    commands: &mut Commands,
    brazier: Entity,
    fixture: &mut Mut<Fixture>,
    is_lit: bool,
) {
    if !fixture.set_if_neq(Fixture::Brazier { is_lit }) {
        return;
    }
    if is_lit {
        commands.entity(brazier).insert(Flame::default());
    } else {
        commands.entity(brazier).remove::<Flame>();
    }
}

/// Each floor of a copy that has just been opened has only one light, at the
/// arrival. When it
/// starts over its braziers go away with everything else, and come back so.
pub(super) fn furnish(
    mut commands: Commands,
    dungeons: Query<&Dungeon>,
    fixtures: Query<(&Fixture, &Belongs)>,
) {
    for dungeon in &dungeons {
        let slot = dungeon.slot;
        if slot.dungeon() != DungeonId::Lighthouse || dungeon.phase == Phase::Sealed {
            continue;
        }
        let is_furnished = fixtures
            .iter()
            .any(|(fixture, owner)| owner.0 == slot && matches!(fixture, Fixture::Brazier { .. }));
        if !is_furnished {
            for storey in slot.storeys() {
                place(&mut commands, storey);
            }
        }
    }
}

fn place(commands: &mut Commands, storey: Storey) {
    let arrival = storey.layout().arrival;
    let places: Vec<Vec2> = storey.tiles_with(BRAZIER).map(tile_center).collect();
    let first = places.iter().copied().min_by(|a, b| {
        let gap = |place: &Vec2| place.distance_squared(arrival);
        gap(a).total_cmp(&gap(b))
    });
    for at in places {
        let is_lit = Some(at) == first;
        let mut brazier = commands.spawn((
            Fixture::Brazier { is_lit },
            Position(at),
            Belongs(storey.slot),
            Replicated,
            DespawnOnExit(AppState::Playing),
        ));
        if is_lit {
            brazier.insert((Flame::default(), Beacon));
        }
    }
}

type Tenders<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static mut Order,
        &'static mut Mover,
        Option<&'static Using>,
    ),
>;

/// Lights and puts out the braziers that people have used. Whoever was about to
/// use the same one stops: two friends would undo each other's work.
pub(super) fn tend(
    mut commands: Commands,
    time: Res<Time>,
    mut used: MessageReader<Used>,
    mut braziers: Query<&mut Fixture>,
    mut flames: Query<&mut Flame>,
    mut people: Tenders,
) {
    for mut flame in &mut flames {
        flame.0 += time.delta_secs();
    }
    let mut done = Vec::new();
    for &Used { what, .. } in used.read() {
        let Ok(mut fixture) = braziers.get_mut(what) else {
            continue;
        };
        let Fixture::Brazier { is_lit } = *fixture else {
            continue;
        };
        if done.contains(&what) {
            continue;
        }
        done.push(what);
        switch(&mut commands, what, &mut fixture, !is_lit);
        for (person, mut order, mut mover, using) in &mut people {
            if using.and_then(Using::what) == Some(what) {
                commands.entity(person).remove::<Using>();
            }
            if *order == Order::Use(what) {
                *order = Order::None;
                mover.stop();
            }
        }
    }
}
