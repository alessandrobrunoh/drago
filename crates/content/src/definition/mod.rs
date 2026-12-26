//! What can be said about a spell, a status, an item and a character.

mod action;
mod actor;
mod attack;
mod category;
mod describe;
mod dungeon;
mod item;
mod npc;
mod rune;
mod spell;
mod stats;
mod status;

pub use action::{Action, Cast};
pub use actor::{ActorDef, Faction};
pub use attack::AttackDef;
pub use category::CategoryDef;
pub use describe::number;
pub use dungeon::{DungeonDef, MAP_SIDE, MapDef};
pub use item::{Ingredient, ItemDef, MOST_GROUPS, MountDef, Need, Slot, Source, SpellGroups};
pub use npc::NpcDef;
pub use rune::RuneDef;
pub use spell::{
    Delivery, DodgeDirection, Effect, EffectKind, Escalation, Look, Motion, Recast, School, Shape,
    Side, SpellDef, Step, Targeting, Toggle, Trail, TrailOrigin, Trigger, Walk,
};
pub use stats::Stats;
pub use status::{ArrowBurst, Control, Dose, LONGEST_STUN, StatusDef};
