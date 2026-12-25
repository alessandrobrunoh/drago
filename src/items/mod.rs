//! Items, inventory, chest and drops.

use bevy::prelude::*;

pub mod catalog;
pub mod chest;
pub mod drops;
pub mod inventory;

use crate::{GameSet, SpawnSet, state::AppState};

pub struct ItemsPlugin;

impl Plugin for ItemsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<inventory::Inventory>()
            .init_resource::<chest::Chest>()
            .add_systems(
                OnEnter(AppState::Playing),
                inventory::apply_equipment.after(SpawnSet),
            )
            .add_systems(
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
