use bevy::ecs::system::EntityCommands;

use super::Executing;
use crate::{
    combat::{
        attack::AutoAttack,
        cast::{Casting, Standing},
        crowd::Assailants,
        fight::InCombat,
        shove::Shove,
    },
    dungeons::Using,
    gathering::Gathering,
    items::{chest::AtChest, crafting::AtCrafter, sack::AtSack, vault::AtVault},
};

/// Ends what a player who fell was doing. Spells that go on end on their own:
/// see `combat/cast/channel.rs` and `combat/runic.rs`.
pub(super) fn still(player: &mut EntityCommands) {
    player
        .remove::<(
            Casting,
            Standing,
            Shove,
            InCombat,
            Gathering,
            Using,
            Executing,
        )>()
        // The chest too: what the dead took from it would be safe.
        .remove::<(AtChest, AtCrafter, AtVault, AtSack)>()
        .insert((AutoAttack::default(), Assailants::default()));
}
