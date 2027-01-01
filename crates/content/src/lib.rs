//! What the game is made of: spells, statuses, items, characters, the people of
//! the city, its markets, the dungeons with their maps and the commands of the
//! chat.
//!
//! Each one is a struct with an attribute that holds its values:
//!
//! ```ignore
//! #[item(
//!     key = "runic_sabre",
//!     name = "Spada",
//!     tier = 1,
//!     slot = Weapon,
//!     attack = melee(Physical, 40.0, 1.0).reaching(3.0),
//!     spells = [[RunicStrike, RunicSpin], [RunicOverhead], [RunicHush]],
//! )]
//! pub struct RunicSabre {}
//! ```
//!
//! What data cannot say goes in an `impl Action` next to the spell: see
//! [`definition::Action`].
//!
//! To add one: a new file, and its `pub mod` line in the `mod.rs` of the folder.
//! The build then asks for whatever else is missing, such as sounds and pictures.
//! The names that can be used in an attribute are in [`prelude`].

pub mod actors;
pub mod categories;
pub mod commands;
pub mod definition;
pub mod dungeons;
pub mod items;
pub mod markets;
pub mod npcs;
pub mod prelude;
pub mod runes;
pub mod spells;
pub mod statuses;

include!(concat!(env!("OUT_DIR"), "/catalog.rs"));

/// A struct with one of the attributes of `drago-macros`.
pub trait Entry {
    type Def: 'static;
    const DEF: &'static Self::Def;
}

/// Changes with any value of the content. Client and server compare it, because
/// each one computes times and areas on its own.
pub fn fingerprint() -> u64 {
    let spells = SpellId::ALL.map(|id| {
        let with_runes = Rune::ALL.map(|rune| id.runic_def(Some(rune)));
        (id.key(), id.def(), with_runes)
    });
    let statuses = StatusId::ALL.map(|id| (id.key(), id.def()));
    let items = ItemId::ALL.map(|id| (id.key(), id.def()));
    let categories = CategoryId::ALL.map(|id| (id.key(), id.def()));
    let runes = Rune::ALL.map(|id| (id.key(), id.def()));
    let actors = ActorKind::ALL.map(|id| (id.key(), id.def()));
    let npcs = NpcId::ALL.map(|id| (id.key(), id.def()));
    let markets = MarketId::ALL.map(|id| (id.key(), id.def()));
    let dungeons = DungeonId::ALL.map(|id| (id.key(), id.def()));
    let maps = MapId::ALL.map(|id| (id.key(), id.def()));
    let commands = CommandId::ALL.map(|id| (id.key(), id.def()));
    let text = format!(
        "{spells:?}{statuses:?}{items:?}{categories:?}{runes:?}{actors:?}{npcs:?}{markets:?}{dungeons:?}{maps:?}{commands:?}"
    );
    // FNV-1a: the same on every system.
    text.bytes().fold(0xCBF2_9CE4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01B3)
    })
}

#[cfg(test)]
mod runic_tests;
