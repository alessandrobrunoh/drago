//! The sacks on the ground between one run of the server and the next, and what
//! else the world takes back when it starts.

use bevy::{platform::collections::HashMap, prelude::*};
use drago_rules::{
    actors::Position,
    dungeons::Slot,
    gold::Ledger,
    guilds::Guilds,
    social::Friends,
    items::{
        sack::{Fallen, Sack, SackContent},
        tabs::LastTab,
    },
    market::{now, trade::Exchange},
    siege::{Sides, Territory},
    world::grid::Map,
};
use uuid::Uuid;

use crate::{
    records::Records,
    storage::{SavedSack, number},
};

/// The number that each sack has in the database.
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
            id: *self.0.entry(entity).or_insert_with(Uuid::new_v4),
            left: content.left(),
            fallen: Fallen {
                name: sack.name.clone(),
                position: position.0,
                gold: content.gold(),
                items: content.items().collect(),
            },
        }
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
/// their territory are as they were left, and the sacks go back where they were
/// with the time they had left.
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
        let entity = commands.spawn(sack.fallen.into_bundle(left)).id();
        numbers.0.insert(entity, sack.id);
    }
}
