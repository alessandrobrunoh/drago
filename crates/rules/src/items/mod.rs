//! Items, inventory, chest, vault, crafters, drops and sacks.

use bevy::prelude::*;

pub mod chest;
pub mod crafting;
pub mod drops;
pub mod inventory;
pub mod sack;
pub mod vault;

/// Every item, who crafts them and where they are sold, written in
/// `drago-content`.
pub mod catalog {
    pub use drago_content::{
        ItemId, MarketId, NpcId, Rune,
        definition::{ItemDef, MOST_GROUPS, MarketDef, MountDef, NpcDef, Slot, Source},
    };
}

use crate::{GameSet, gold::Ledger};

pub struct ItemsPlugin;

impl Plugin for ItemsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<chest::Chest>()
            .init_resource::<Ledger>()
            .add_message::<sack::Fallen>()
            .add_systems(
                FixedUpdate,
                (
                    (inventory::apply_equipment, inventory::show_worn).in_set(GameSet::World),
                    (
                        chest::follow_dragon,
                        chest::close_when_far,
                        crafting::close_when_far,
                        vault::close_when_far,
                        sack::place_sacks,
                        sack::pass_time,
                        sack::show_sacks,
                    )
                        .chain()
                        .in_set(GameSet::Loot),
                ),
            );
    }
}
