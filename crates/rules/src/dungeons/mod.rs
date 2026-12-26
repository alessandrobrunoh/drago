//! Dungeons: portals in the open world, each one with a copy behind it.
//!
//! What a dungeon is made of, maps included, is written in `drago-content`. Each
//! copy is a [`Slot`], and behind a portal there is always the same one: whoever
//! goes through finds who went before. Each floor of a copy, or [`Storey`], has a
//! fixed place on the map.
//!
//! * [`doors`]: what players use by clicking it, and how they come and go;
//! * [`floors`]: the ways from a floor to the next, and what opens them;
//! * [`copies`]: how a copy starts, goes on and ends;
//! * one module for each dungeon, with what its boss does besides its spells.

pub mod copies;
pub mod dead_dragon;
pub mod doors;
pub mod floors;
pub mod lighthouse;
pub mod masquerade;
pub mod slots;

pub use copies::{Belongs, Boss, Closing, Dungeon, Phase};
pub use doors::{Arriving, Fixture, Inside, Used, Using};
pub use drago_content::{
    DungeonId,
    definition::{DungeonDef, MAP_SIDE, MapDef},
};
pub use floors::{Stragglers, Way};
pub use slots::{FLOORS, Lair, Layout, SLOTS, Slot, Storey};

use std::time::Duration;

use bevy::{prelude::*, time::common_conditions::on_timer};

use crate::{GameSet, actors::player, state::AppState};

/// Between two looks at where the last enemies are.
const POINTING: Duration = Duration::from_secs(1);
/// Between two looks at who is around the small chests.
const OPENING: Duration = Duration::from_millis(250);

pub(crate) struct DungeonsPlugin;

impl Plugin for DungeonsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<copies::Vacancies>()
            .add_message::<Used>()
            .add_systems(OnEnter(AppState::Playing), copies::forget)
            .add_systems(
                FixedUpdate,
                (
                    (copies::open_portals, copies::guard_bosses)
                        .chain()
                        .in_set(GameSet::World),
                    (
                        doors::interrupt,
                        doors::finish,
                        doors::go_through,
                        floors::go_through,
                        doors::settle,
                    )
                        .chain()
                        .after(player::follow_orders)
                        .in_set(GameSet::Decide),
                    (
                        floors::count_enemies,
                        floors::open_ways,
                        floors::point_out.run_if(on_timer(POINTING)),
                        floors::open_small_chests.run_if(on_timer(OPENING)),
                        copies::celebrate,
                    )
                        .chain()
                        .in_set(GameSet::Aftermath),
                    copies::close.in_set(GameSet::Loot),
                ),
            );
        dead_dragon::build(app);
        lighthouse::build(app);
        masquerade::build(app);
    }
}
