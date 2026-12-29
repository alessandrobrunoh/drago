//! The siege test: two guilds, their field banners, the walls of one territory
//! and the two rounds fought for it. The state of the territory and its rules
//! are in [`crate::world::territory`]; here is what characters do with it.
//!
//! Without a plot on the map nothing here does anything.

mod banner;
mod commands;
mod guild;
mod work;

pub use commands::{guild_command, siege_command};
pub use guild::{Guild, GuildId, GuildRank, Guilds};
pub use work::has_tool;

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

pub use crate::world::territory::{
    BLOW_EVERY, CLAIM_TIME, Phase, Plot, Refusal, SavedTerritory, Slot, SlotKind, StructureRef,
    Territory,
};
use crate::{
    GameSet,
    actors::{Mover, Player, Position, player},
    combat::fight,
    world::{
        grid::{Map, tile_center, tile_of},
        heights::square,
    },
};

/// The field banner of this player is raised: it gives the aura.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Banner;

/// The player is striking a wall, a gate or the core.
#[derive(Component, Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Striking {
    pub target: StructureRef,
    /// Seconds before the next blow, with a normal attack speed. Clients are
    /// told when a blow lands.
    pub wait: f32,
}

/// The player is claiming the broken core.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Claiming {
    pub elapsed: f32,
}

impl Claiming {
    pub fn progress(&self) -> f32 {
        (self.elapsed / CLAIM_TIME).clamp(0.0, 1.0)
    }
}

/// Something to save changed: pieces built or fallen, the end of a siege, the
/// owner or the memberships. Blows alone do not count.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct TerritoryChanges(bool);

impl TerritoryChanges {
    pub fn mark(&mut self) {
        self.0 = true;
    }

    /// Whether something changed since the last time this was asked.
    pub fn take(&mut self) -> bool {
        std::mem::take(&mut self.0)
    }
}

pub struct SiegePlugin;

impl Plugin for SiegePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Territory>()
            .init_resource::<Guilds>()
            .init_resource::<TerritoryChanges>()
            .add_systems(
                FixedUpdate,
                (
                    (
                        wear_guilds,
                        commands::obey,
                        // In the same step as a piece appears.
                        raise_walls,
                        push_out,
                        banner::lower_banners,
                        banner::give_auras,
                    )
                        .chain()
                        .in_set(GameSet::World),
                    work::follow_orders
                        .after(player::follow_orders)
                        .in_set(GameSet::Decide),
                    (work::strike, raise_walls)
                        .chain()
                        .after(fight::remember_blows)
                        .in_set(GameSet::Combat),
                    // A blow of this very step comes before the end of a claim,
                    // and a finished claim before the end of the time.
                    (work::claim, work::pass_time)
                        .chain()
                        .in_set(GameSet::Aftermath),
                ),
            );
    }
}

/// Puts on every player the membership that is written down for them.
fn wear_guilds(
    mut commands: Commands,
    guilds: Res<Guilds>,
    players: Query<(Entity, &Player, Option<&Guild>)>,
) {
    for (entity, player, worn) in &players {
        let guild = guilds.0.get(&player.id);
        if guild == worn {
            continue;
        }
        match guild {
            Some(guild) => commands.entity(entity).insert(*guild),
            None => commands.entity(entity).remove::<Guild>(),
        };
    }
}

/// Makes the walls of the map those of the pieces that stand, and stops who was
/// about to walk through a new one.
fn raise_walls(
    territory: Res<Territory>,
    mut map: ResMut<Map>,
    mut walkers: Query<(&Position, &mut Mover)>,
) {
    let Some(plot) = map.plot else {
        return;
    };
    // The map is written only when a piece appears or goes: it is drawn again.
    if territory.is_raised(plot, &map) {
        return;
    }
    let built = territory.raise(plot, &mut map);
    for (position, mut mover) in &mut walkers {
        if mover.crosses(position.0, &built) {
            mover.stop();
        }
    }
}

/// Nobody stays inside a wall, as who comes back where one was built in the
/// meantime.
fn push_out(map: Res<Map>, mut players: Query<&mut Position, (With<Player>, Changed<Position>)>) {
    const AROUND: i32 = 3;
    if map.plot.is_none() {
        return;
    }
    for mut position in &mut players {
        if !map.tile_at(position.0).is_some_and(|tile| tile.is_wall()) {
            continue;
        }
        let free = square(AROUND)
            .map(|offset| tile_of(position.0) + offset)
            .filter(|at| map.is_walkable(*at))
            .map(tile_center)
            .min_by(|a, b| {
                let here = position.0;
                here.distance_squared(*a)
                    .total_cmp(&here.distance_squared(*b))
            });
        if let Some(free) = free {
            position.0 = free;
        }
    }
}

/// On a client only the clocks run: the server says what happens.
pub(crate) fn follow_siege(
    time: Res<Time>,
    mut territory: ResMut<Territory>,
    mut claiming: Query<&mut Claiming>,
    mut striking: Query<&mut Striking>,
) {
    territory
        .bypass_change_detection()
        .run_clock(time.delta_secs());
    for mut claim in &mut claiming {
        claim.bypass_change_detection().elapsed += time.delta_secs();
    }
    for mut blow in &mut striking {
        let blow = blow.bypass_change_detection();
        blow.wait = (blow.wait - time.delta_secs()).max(0.0);
    }
}
