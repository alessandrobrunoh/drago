//! Server-side handling of what is asked to who looks after runes and wear.

use bevy::prelude::*;

use super::PlayerCommand;
use crate::{
    config::WALK_AWAY,
    gold::{Gold, Ledger},
    items::{
        catalog::NpcService, crafting::AtCrafter, inventory::Inventory, repair::repair,
        rune_purchase::buy_rune, rune_replacement::replace_rune, service_refusal::ServiceRefusal,
    },
    world::grid::Map,
};

/// What the server knows about who asks.
pub(super) struct Customer<'a> {
    pub at_crafter: Option<&'a AtCrafter>,
    pub position: Vec2,
    pub is_fighting: bool,
    pub is_riding: bool,
}

impl Customer<'_> {
    /// The service of the window that is open, if who offers it is still near.
    fn service(&self, map: &Map) -> Option<NpcService> {
        let npc = self.at_crafter?.0;
        let place = map.city?.place_of(npc)?;
        npc.def()
            .service
            .filter(|_| self.position.distance(place) <= WALK_AWAY)
    }
}

/// Whether a command is for a service. A rune is replaced for free at Oreste
/// too, in the builds for trying: see `runic`.
pub(super) fn is_for_service(command: PlayerCommand, at_crafter: Option<&AtCrafter>) -> bool {
    match command {
        PlayerCommand::BuyRune(_) | PlayerCommand::Repair { .. } => true,
        PlayerCommand::ReplaceRune { .. } => {
            at_crafter.is_some_and(|at| at.0.def().service == Some(NpcService::ChangesRunes))
        }
        _ => false,
    }
}

/// Does what was asked, or nothing and says why.
pub(super) fn serve(
    command: PlayerCommand,
    customer: &Customer,
    map: &Map,
    inventory: &mut Mut<Inventory>,
    gold: &mut Mut<Gold>,
    ledger: &mut Ledger,
) -> Result<(), ServiceRefusal> {
    if customer.is_fighting {
        return Err(ServiceRefusal::Fighting);
    }
    if customer.is_riding {
        return Err(ServiceRefusal::Mounted);
    }
    let service = customer.service(map).ok_or(ServiceRefusal::TooFar)?;
    // On copies: what is refused is neither sent nor saved.
    let mut after = Inventory::clone(inventory);
    let mut left = **gold;
    match (command, service) {
        (PlayerCommand::BuyRune(rune), NpcService::SellsRunes) => {
            buy_rune(&mut after, &mut left, rune, ledger)?;
        }
        (PlayerCommand::ReplaceRune { weapon, rune }, NpcService::ChangesRunes) => {
            replace_rune(&mut after, &mut left, weapon, rune, ledger)?;
        }
        (PlayerCommand::Repair { place, item }, NpcService::Repairs { fee }) => {
            // Something else may have moved there in the meantime.
            if after.carried(place).is_none_or(|found| found.id != item) {
                return Err(ServiceRefusal::NoItem);
            }
            repair(&mut after, &mut left, place, fee, ledger)?;
        }
        // The window of somebody else is open.
        _ => return Err(ServiceRefusal::TooFar),
    }
    inventory.set_if_neq(after);
    gold.set_if_neq(left);
    Ok(())
}
