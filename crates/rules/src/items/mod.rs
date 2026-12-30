//! Items, inventory, chest, vault, crafters, drops, sacks and piles of Gold.

use bevy::prelude::*;

pub mod chest;
mod condition;
pub mod crafting;
pub mod drops;
pub mod durability;
pub mod inventory;
pub mod pile;
pub mod rarity;
pub mod repair;
pub mod repair_quote;
pub mod rune_purchase;
pub mod rune_replacement;
pub mod sack;
pub mod service_refusal;
pub mod tabs;
pub mod vault;
pub mod wear;
pub mod worn_piece;

/// Every item, who crafts them and where they are sold, written in
/// `drago-content`.
pub mod catalog {
    pub use drago_content::{
        ItemId, MarketId, NpcId, Rune,
        definition::{ItemDef, MOST_GROUPS, MarketDef, MountDef, NpcDef, NpcService, Slot, Source},
    };
}

use crate::{GameSet, actors::player, gold::Ledger};

pub struct ItemsPlugin;

impl Plugin for ItemsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<chest::Chest>()
            .init_resource::<Ledger>()
            .init_resource::<tabs::LastTab>()
            .init_resource::<tabs::TabChanges>()
            .add_message::<sack::Fallen>()
            .add_systems(
                FixedUpdate,
                (
                    (inventory::apply_equipment, inventory::show_worn).in_set(GameSet::World),
                    tabs::answer_requests
                        .after(player::handle_commands)
                        .in_set(GameSet::Decide),
                    // After what closed the vault, or took a role away.
                    tabs::show_tabs
                        .after(vault::close_when_far)
                        .in_set(GameSet::Loot),
                    (
                        chest::follow_dragon,
                        chest::close_when_far,
                        crafting::close_when_far,
                        vault::close_when_far,
                        sack::place_fallen,
                        pile::tend_piles,
                        sack::pass_time,
                        sack::show_sacks,
                    )
                        .chain()
                        .in_set(GameSet::Loot),
                    // After the blows of this step.
                    wear::wear_items.in_set(GameSet::Aftermath),
                ),
            );
    }
}
