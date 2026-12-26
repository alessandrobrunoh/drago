//! Items, inventory, chest, vault, crafters and drops.

use bevy::prelude::*;

pub mod chest;
pub mod crafting;
pub mod drops;
pub mod inventory;
pub mod vault;

/// Every item and who crafts them, written in `drago-content`.
pub mod catalog {
    pub use drago_content::{
        ItemId, NpcId,
        definition::{ItemDef, MOST_GROUPS, MountDef, NpcDef, Slot, Source},
    };
}

use crate::GameSet;

pub struct ItemsPlugin;

impl Plugin for ItemsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<chest::Chest>().add_systems(
            FixedUpdate,
            (
                (inventory::apply_equipment, inventory::show_worn).in_set(GameSet::World),
                (
                    chest::follow_dragon,
                    chest::close_when_far,
                    crafting::close_when_far,
                    vault::close_when_far,
                    drops::remove_far_items,
                )
                    .chain()
                    .in_set(GameSet::Loot),
            ),
        );
    }
}
