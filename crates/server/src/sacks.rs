//! The sacks and the piles of Gold on the ground between one run of the server
//! and the next, and what else the world takes back when it starts.
//!
//! Both are rows of `sacks`: a row with Gold and no items is a pile.

use bevy::{platform::collections::HashMap, prelude::*};
use drago_rules::{
    actors::Position,
    dungeons::Slot,
    gold::Ledger,
    guilds::Guilds,
    items::{
        pile::{GoldPile, PileClock},
        sack::{self, Fallen, Sack, SackContent},
        tabs::LastTab,
    },
    market::{now, trade::Exchange},
    siege::{Sides, Territory},
    social::Friends,
    world::grid::Map,
};
use uuid::Uuid;

use crate::{
    records::Records,
    storage::{SavedSack, number},
};

/// The number that each sack and each pile has in the database.
#[derive(Resource, Default)]
pub(crate) struct Numbers(HashMap<Entity, Uuid>);

impl Numbers {
    /// What to keep of a sack. A new one gets its number, and so do its items.
    pub fn saved(
        &mut self,
        entity: Entity,
        sack: &Sack,
        position: &Position,
        content: &mut SackContent,
    ) -> SavedSack {
        number(content.items_mut());
        SavedSack {
            id: self.of(entity),
            left: content.left(),
            fallen: Fallen {
                name: sack.name.clone(),
                position: position.0,
                gold: 0,
                items: content.items().collect(),
            },
        }
    }

    /// What to keep of a pile of Gold.
    pub fn saved_pile(
        &mut self,
        entity: Entity,
        pile: &GoldPile,
        position: &Position,
        clock: &PileClock,
    ) -> SavedSack {
        SavedSack {
            id: self.of(entity),
            left: clock.left(),
            fallen: Fallen {
                // Nobody is told whose a pile was.
                name: String::new(),
                position: position.0,
                gold: pile.amount,
                items: Vec::new(),
            },
        }
    }

    fn of(&mut self, entity: Entity) -> Uuid {
        *self.0.entry(entity).or_insert_with(Uuid::new_v4)
    }

    pub fn find(&self, sack: Entity) -> Option<Uuid> {
        self.0.get(&sack).copied()
    }

    /// The sack is not there any more. Nothing when it was never saved.
    pub fn forget(&mut self, sack: Entity) -> Option<Uuid> {
        self.0.remove(&sack)
    }
}

/// Before anybody enters: the markets open again, the guilds, the sides and
/// their territory are as they were left, and the sacks and piles go back where
/// they were with the time they had left.
pub(crate) fn put_back(
    mut commands: Commands,
    mut records: ResMut<Records>,
    mut numbers: ResMut<Numbers>,
    mut ledger: ResMut<Ledger>,
    mut exchange: ResMut<Exchange>,
    mut territory: ResMut<Territory>,
    mut sides: ResMut<Sides>,
    (mut guilds, mut last_tab): (ResMut<Guilds>, ResMut<LastTab>),
    mut friends: ResMut<Friends>,
    mut map: ResMut<Map>,
) {
    let Some(saved) = records.take_saved() else {
        return;
    };
    *ledger = saved.ledger;
    *exchange = saved.exchange;
    // Time passed for the orders while the server was off.
    exchange.end_old(now());
    *sides = saved.sides;
    *guilds = saved.guilds;
    *friends = saved.friends;
    // Two tabs never have the same number.
    *last_tab = LastTab(saved.last_tab);
    *territory = Territory::restored(saved.territory);
    // Who enters before the first step of the rules must already find the walls.
    // The rules then see them raised and leave the map alone.
    if let Some(plot) = map.plot
        && !territory.is_raised(plot, &map)
    {
        territory.raise(plot, &mut map);
    }
    for sack in saved.sacks {
        // The dungeons start again: nobody can go back to what was inside.
        let is_lost = Slot::at(sack.fallen.position).is_some();
        let left = if is_lost { 0.0 } else { sack.left };
        // A row with both is from before the piles: it becomes a sack and a
        // pile. The first save writes the two together, so a server stopped
        // before it still finds the old row, whole.
        let position = sack.fallen.position;
        let pile_at = if sack.fallen.items.is_empty() {
            position
        } else {
            sack::beside(&map, position)
        };
        let (bag, pile) = sack.fallen.put_down(&mut commands, pile_at, left);
        // The row stays with the sack: a pile split from it gets a new one.
        if let Some(entity) = bag.or(pile) {
            numbers.0.insert(entity, sack.id);
        }
    }
}
