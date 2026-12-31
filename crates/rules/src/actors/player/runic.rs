//! Server-side handling for rune socketing commands.

use super::PlayerCommand;
use crate::items::{catalog::NpcId, crafting::AtCrafter, inventory::Inventory};

/// Handles runic commands after the common player-state and combat checks.
pub(super) fn handle_command(
    inventory: &mut Inventory,
    command: PlayerCommand,
    at_crafter: Option<&AtCrafter>,
) {
    match command {
        PlayerCommand::SocketRune { weapon, rune } => {
            inventory.set_rune(weapon, rune, false);
        }
        PlayerCommand::ReplaceRune { weapon, rune }
            if cfg!(debug_assertions)
                && at_crafter.is_some_and(|at| at.0 == NpcId::FreeCrafter) =>
        {
            inventory.set_rune(weapon, rune, true);
        }
        _ => {}
    }
}
