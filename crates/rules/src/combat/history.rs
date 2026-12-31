use bevy::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Message, Serialize, Deserialize)]
pub struct HistoryRequest;

#[derive(Clone, Default, PartialEq, Resource, Message, Serialize, Deserialize)]
pub struct History {
    pub kills: i64,
    pub deaths: i64,
    pub recent: Vec<Report>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Report {
    pub id: i64,
    pub at: i64,
    pub killer: Option<String>,
    pub victim: String,
    pub killer_equipment: Vec<String>,
    pub victim_equipment: Vec<String>,
    pub fame_awarded: i64,
}
use crate::{
    actors::Player,
    items::{catalog::Slot, inventory::Inventory},
};

#[derive(Clone, Debug)]
pub struct Fighter {
    pub id: u64,
    pub name: String,
    pub equipment: Vec<String>,
}

impl Fighter {
    fn snapshot(player: &Player, inventory: &Inventory) -> Self {
        let equipment = Slot::ALL
            .into_iter()
            .filter_map(|slot| inventory.equipped(slot))
            .map(|item| {
                let spells = item
                    .spells()
                    .map(|spell| spell.def().name)
                    .collect::<Vec<_>>()
                    .join(", ");
                let name = item.def().full_name();
                // The foods have no spells.
                if spells.is_empty() {
                    name
                } else {
                    format!("{name}: {spells}")
                }
            })
            .collect();
        Self {
            id: player.id,
            name: player.name.clone(),
            equipment,
        }
    }
}

#[derive(Clone, Debug, Message)]
pub struct Defeat {
    pub victim: Fighter,
    pub killer: Option<Fighter>,
    pub at: u64,
}

pub(crate) fn record(
    out: &mut MessageWriter<Defeat>,
    people: &Query<(&Player, &Inventory)>,
    victim: Entity,
    killer: Option<Entity>,
) {
    let Ok((player, inventory)) = people.get(victim) else {
        return;
    };
    if player.id == 0 {
        return;
    }
    let killer = killer
        .filter(|&killer| killer != victim)
        .and_then(|killer| people.get(killer).ok())
        .filter(|(who, _)| who.id != 0)
        .map(|(who, bag)| Fighter::snapshot(who, bag));
    out.write(Defeat {
        victim: Fighter::snapshot(player, inventory),
        killer,
        at: crate::market::now(),
    });
}
