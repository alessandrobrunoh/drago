//! Dungeons: portals in the open world, each one with a copy behind it.
//!
//! What a dungeon is made of, map included, is written in `drago-content`. Each
//! copy has a fixed place on the map, its [`Slot`], and behind a portal there is
//! always the same one: whoever goes through finds who went before.
//!
//! * [`doors`]: what players use by clicking it, and how they come and go;
//! * [`copies`]: how a copy starts, goes on and ends;
//! * one module for each dungeon, with what its boss does besides its spells.

pub mod copies;
pub mod dead_dragon;
pub mod doors;
pub mod lighthouse;
pub mod masquerade;
pub mod slots;

pub use copies::{Belongs, Boss, Closing, Dungeon, Phase};
pub use doors::{Arriving, Fixture, Inside, Used, Using};
pub use drago_content::{
    DungeonId,
    definition::{DungeonDef, MAP_SIDE, MapDef},
};
pub use slots::{Layout, SLOTS, Slot};

use bevy::prelude::*;

use crate::{GameSet, actors::player, state::AppState};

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
                        doors::settle,
                    )
                        .chain()
                        .after(player::follow_orders)
                        .in_set(GameSet::Decide),
                    (copies::count_enemies, copies::celebrate)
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
