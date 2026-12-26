//! Wood, stone and ore from the trees and the rocks of the world.

use bevy::{
    platform::collections::{HashMap, HashSet},
    prelude::*,
};
use bevy_replicon::prelude::Replicated;
use serde::{Deserialize, Serialize};

use crate::{
    GameSet,
    actors::{
        Mover, Position,
        player::{self, Order},
    },
    combat::{cast::CastRequest, damage::Dead, shove::Shove, status::Statuses},
    config::{GATHER_TIMES, NEAR_CITY, PIECES, REGROWTH, REGROWTH_NEAR, TOOL_FACTORS},
    items::{
        catalog::ItemId,
        inventory::{Inventory, Item},
    },
    mounts::{Calling, Riding},
    state::AppState,
    world::{
        grid::{Map, tile_center},
        sources::Vein,
    },
};

/// The player is taking pieces from a tree or a rock.
#[derive(Component, Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Gathering {
    /// Tile of the tree or of the rock.
    pub at: IVec2,
    /// Tool worn when this piece started. Changing it starts the piece again.
    pub tool: Option<ItemId>,
    pub elapsed: f32,
    /// Seconds for one piece.
    pub time: f32,
}

impl Gathering {
    pub fn new(at: IVec2, vein: Vein, tool: Option<ItemId>) -> Self {
        Self {
            at,
            tool,
            elapsed: 0.0,
            time: piece_time(vein, tool),
        }
    }

    pub fn progress(&self) -> f32 {
        (self.elapsed / self.time).clamp(0.0, 1.0)
    }
}

/// Pieces left in a tree or a rock from which somebody took at least one. The
/// others are only on the map, and are full.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Deposit {
    pub at: IVec2,
    /// Less than [`PIECES`]. Zero when nothing is left.
    pub left: u8,
}

/// Seconds to gather one piece.
pub fn piece_time(vein: Vein, tool: Option<ItemId>) -> f32 {
    GATHER_TIMES[usize::from(vein.tier) - 1] * tool_factor(vein, tool)
}

/// Whether a tree or a rock can be gathered with this tool, or with bare hands.
/// A better tool than needed is always good.
pub fn is_enough(vein: Vein, tool: Option<ItemId>) -> bool {
    let needed = vein.material().def().needs_tool;
    needed.is_none_or(|needed| useful_tier(vein, tool).is_some_and(|tier| tier >= needed))
}

fn tool_factor(vein: Vein, tool: Option<ItemId>) -> f32 {
    useful_tier(vein, tool).map_or(1.0, |tier| TOOL_FACTORS[usize::from(tier) - 1])
}

/// Tier of the tool. One made for another material is worth nothing.
fn useful_tier(vein: Vein, tool: Option<ItemId>) -> Option<u8> {
    tool.map(ItemId::def)
        .filter(|def| def.gathers == Some(vein.source))
        .and_then(|def| def.tier)
}

/// Pieces left on a tile, if there is something to gather.
pub fn pieces_left<'a>(at: IVec2, deposits: impl IntoIterator<Item = &'a Deposit>) -> u8 {
    deposits
        .into_iter()
        .find(|deposit| deposit.at == at)
        .map_or(PIECES, |deposit| deposit.left)
}

/// Seconds before a deposit is full again. Every piece taken starts them again.
#[derive(Component, Clone, Copy, Debug)]
struct Regrowth(f32);

impl Regrowth {
    fn at(map: &Map, tile: IVec2) -> Self {
        let is_near = tile_center(tile).distance(map.start) <= NEAR_CITY;
        Self(if is_near { REGROWTH_NEAR } else { REGROWTH })
    }
}

pub(crate) struct GatheringPlugin;

impl Plugin for GatheringPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            (interrupt, gather, regrow)
                .chain()
                .after(player::follow_orders)
                .in_set(GameSet::Decide),
        );
    }
}

type Gatherers<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Mover,
        &'static Order,
        &'static Statuses,
        Has<Shove>,
        Has<Dead>,
        Has<Calling>,
        Has<Riding>,
    ),
    With<Gathering>,
>;

/// Hands are busy: whoever does something else stops gathering. A blow does not
/// stop anybody.
fn interrupt(
    mut commands: Commands,
    mut requests: MessageReader<CastRequest>,
    gatherers: Gatherers,
) {
    let casters: HashSet<Entity> = requests.read().map(|request| request.caster).collect();
    for (entity, mover, order, statuses, is_shoved, is_dead, is_calling, is_riding) in &gatherers {
        let is_busy = mover.is_moving()
            || *order != Order::None
            || casters.contains(&entity)
            || statuses.is_stunned()
            || is_shoved
            || is_dead
            || is_calling
            || is_riding;
        if is_busy {
            commands.entity(entity).remove::<Gathering>();
        }
    }
}

/// Gives everybody their pieces. It is a single system, so that two people never
/// take the same piece.
fn gather(
    mut commands: Commands,
    time: Res<Time>,
    map: Res<Map>,
    mut gatherers: Query<(Entity, &mut Gathering, &mut Inventory)>,
    mut deposits: Query<(&mut Deposit, &mut Regrowth)>,
) {
    // Touched for the first time in this step: the query does not have them yet.
    let mut touched: HashMap<IVec2, u8> = HashMap::default();
    for (entity, mut gathering, mut inventory) in &mut gatherers {
        let at = gathering.at;
        let deposit = deposits.iter_mut().find(|(deposit, _)| deposit.at == at);
        let left = match &deposit {
            Some((deposit, _)) => deposit.left,
            None => touched.get(&at).copied().unwrap_or(PIECES),
        };
        let Some(vein) = map.vein(at).filter(|_| left > 0) else {
            commands.entity(entity).remove::<Gathering>();
            continue;
        };
        let tool = inventory.tool();
        if gathering.tool != tool {
            // Taken off, or changed with one that is not good enough.
            if !is_enough(vein, tool) {
                commands.entity(entity).remove::<Gathering>();
                continue;
            }
            *gathering = Gathering::new(at, vein, tool);
        }
        // The passing of time is not worth telling the clients.
        let clock = gathering.bypass_change_detection();
        clock.elapsed += time.delta_secs();
        if clock.elapsed < clock.time {
            continue;
        }

        let piece = Item::new(vein.material());
        if !inventory.has_room(piece) {
            commands.entity(entity).remove::<Gathering>();
            continue;
        }
        inventory.add(piece);
        let left = left - 1;
        if let Some((mut deposit, mut regrowth)) = deposit {
            deposit.left = left;
            *regrowth = Regrowth::at(&map, at);
        } else {
            touched.insert(at, left);
        }
        if left > 0 && inventory.has_room(piece) {
            *gathering = Gathering::new(at, vein, tool);
        } else {
            commands.entity(entity).remove::<Gathering>();
        }
    }
    for (at, left) in touched {
        commands.spawn((
            Deposit { at, left },
            Regrowth::at(&map, at),
            Position(tile_center(at)),
            Replicated,
            DespawnOnExit(AppState::Playing),
        ));
    }
}

/// Without its deposit a tile is full, as the map says.
fn regrow(
    mut commands: Commands,
    time: Res<Time>,
    mut deposits: Query<(Entity, &mut Regrowth), With<Deposit>>,
) {
    for (entity, mut regrowth) in &mut deposits {
        regrowth.0 -= time.delta_secs();
        if regrowth.0 <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

/// On a client only the clock of a piece runs: the server says when it is taken.
pub(crate) fn follow_gathering(time: Res<Time>, mut gatherers: Query<&mut Gathering>) {
    for mut gathering in &mut gatherers {
        gathering.bypass_change_detection().elapsed += time.delta_secs();
    }
}
