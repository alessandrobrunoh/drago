//! Spells, statuses, auto attacks, damage and death.

use bevy::prelude::*;

pub mod action;
pub mod attack;
pub mod cast;
pub mod control;
pub mod crowd;
pub mod damage;
pub mod effects;
pub mod fight;
pub mod knocked_out;
pub mod mana;
pub mod projectile;
pub mod pvp_fight;
pub mod recap;
pub mod history;
pub mod runic;
pub mod shapes;
pub mod shove;
pub mod stats;
pub mod status;

pub use drago_content::definition;

/// Every spell and status, written in `drago-content`.
pub mod spells {
    pub use drago_content::{SpellId, StatusId};
}

use crate::{GameSet, actors::threat};

pub struct CombatPlugin;

impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<cast::CastCount>()
            .add_message::<cast::CastRequest>()
            .add_message::<cast::CombatEvent>()
            .add_message::<damage::Died>()
            .add_message::<history::Defeat>()
            .add_message::<fight::Blow>()
            .add_message::<recap::Tally>()
            .add_systems(
                FixedUpdate,
                // Always in this order, or the same fight could end differently.
                (
                    (
                        status::run_statuses,
                        crowd::forget_assailants,
                        cast::tick_cooldowns,
                        mana::recover_mana,
                    )
                        .chain(),
                    (
                        cast::start_casts,
                        cast::progress_casts,
                        cast::progress_channels,
                        cast::run_spells,
                        runic::tick_toggles,
                        projectile::fly,
                        projectile::surge,
                        attack::strike,
                    )
                        .chain(),
                    shove::move_shoved,
                    shove::strike_contacts,
                    (
                        fight::remember_blows,
                        threat::add_threat,
                        recap::record_tallies,
                        damage::mark_dead,
                        recap::write_recaps,
                        fight::recover_health,
                    )
                        .chain(),
                )
                    .chain()
                    .in_set(GameSet::Combat),
            );
    }
}
