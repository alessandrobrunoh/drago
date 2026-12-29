//! What one can write in the chat after a `/`. What each one does is in
//! `crates/rules/src/social/commands.rs`.

pub mod guild;
pub mod help;
pub mod invite;
pub mod leave;
pub mod siege;
pub mod spawn;

use crate::CommandId;

impl CommandId {
    /// By its key or by another of its names, without the `/`.
    pub fn named(name: &str) -> Option<Self> {
        let name = name.to_lowercase();
        Self::ALL
            .into_iter()
            .find(|id| id.key() == name || id.def().aliases.contains(&name.as_str()))
    }
}
