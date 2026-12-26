//! Items, inventory, chest and drops.

use bevy::prelude::*;

pub mod chest;
pub mod drops;
pub mod inventory;

/// Every item, written in `drago-content`.
pub mod catalog {
    pub use drago_content::{
        ItemId,
        definition::{ItemDef, MOST_GROUPS, MountDef, Slot},
    };
}

use crate::GameSet;

pub struct ItemsPlugin;

impl Plugin for ItemsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<chest::Chest>().add_systems(
            FixedUpdate,
            (
                inventory::apply_equipment.in_set(GameSet::World),
                (
                    chest::follow_dragon,
                    chest::close_when_far,
                    drops::remove_far_items,
                )
                    .chain()
                    .in_set(GameSet::Loot),
            ),
        );
    }
}
