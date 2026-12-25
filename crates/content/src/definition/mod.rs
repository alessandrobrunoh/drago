//! What can be said about a spell, a status, an item and a character.

mod actor;
mod describe;
mod item;
mod spell;
mod status;

pub use actor::{ActorDef, Faction};
pub use item::{ItemDef, ItemSpells, MountDef, Slot};
pub use spell::{Effect, EffectKind, Look, Shape, Side, SpellDef, Step, Targeting};
pub use status::StatusDef;
