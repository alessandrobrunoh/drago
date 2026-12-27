//! What an enemy leaves when it dies, drawn from its card.

use bevy::math::Vec2;
use drago_content::definition::Loot;

use super::{inventory::Item, sack::Fallen};
use crate::{
    actors::ActorKind,
    gold::{GoldReason, Ledger},
    world::random::Rng,
};

/// Everything that an enemy leaves this time. Often there is only Gold.
pub fn loot(kind: ActorKind, rng: &mut Rng) -> (u64, Vec<Item>) {
    let def = kind.def();
    let gold = range(def.gold.least, def.gold.most, rng);
    let items = def.loot.iter().filter_map(|loot| draw(loot, rng)).collect();
    (gold.into(), items)
}

fn draw(loot: &Loot, rng: &mut Rng) -> Option<Item> {
    if rng.unit() * 100.0 >= loot.chance {
        return None;
    }
    let mut item = Item::new(rng.pick(loot.items));
    let count = range(loot.least.into(), loot.most.into(), rng);
    item.count = u8::try_from(count).unwrap_or(loot.most);
    Some(item)
}

/// A whole number, both ends included.
fn range(least: u32, most: u32, rng: &mut Rng) -> u32 {
    let options = most.saturating_sub(least) as usize + 1;
    least + rng.below(options) as u32
}

fn draw(loot: &Loot, rng: &mut Rng) -> Option<Item> {
    if rng.unit() * 100.0 >= loot.chance {
        return None;
    }
    let mut item = Item::new(rng.pick(loot.items));
    let count = range(loot.least.into(), loot.most.into(), rng);
    item.count = u8::try_from(count).unwrap_or(loot.most);
    Some(item)
}

/// The sack of an enemy, and the new Gold written down.
pub(crate) fn sack_of(
    kind: ActorKind,
    position: Vec2,
    rng: &mut Rng,
    ledger: &mut Ledger,
) -> Fallen {
    let (gold, items) = loot(kind, rng);
    ledger.count(GoldReason::Enemies, gold);
    Fallen {
        name: kind.def().name.to_owned(),
        position,
        gold,
        items,
    }
}
