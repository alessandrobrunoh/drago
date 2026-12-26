//! What can be said about a spell, a status, an item and a character.

mod action;
mod actor;
mod attack;
mod command;
mod describe;
mod dungeon;
mod item;
mod loot;
mod market;
mod npc;
mod spell;
mod stats;
mod status;

pub use action::{Action, Cast};
pub use actor::{ActorDef, Faction};
pub use attack::AttackDef;
pub use command::CommandDef;
pub use describe::number;
pub use dungeon::{DungeonDef, MAP_SIDE, MOST_FLOORS, MapDef, SECRETS};
pub use item::{Ingredient, ItemDef, MOST_GROUPS, MountDef, Need, Slot, Source, SpellGroups};
pub use loot::{GoldRange, Loot};
pub use market::MarketDef;
pub use npc::NpcDef;
pub use spell::{
    Delivery, Effect, EffectKind, Look, Motion, School, Shape, Side, SpellDef, Step, Targeting,
    Walk,
};
pub use stats::Stats;
pub use status::{ArrowBurst, Control, Dose, LONGEST_STUN, StatusDef};
