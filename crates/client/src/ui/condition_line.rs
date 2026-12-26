//! Rarity, durability and rune of an item in one line, for the lists where
//! somebody decides whether to take it.

use super::runic::rune_name;
use crate::items::{durability, inventory::Item};

/// Nothing for what has neither rarity nor wear, such as materials.
pub fn condition_line(item: &Item) -> Option<String> {
    let mut parts = Vec::new();
    if item.has_rarity() {
        parts.push(item.rarity.name().to_owned());
    }
    if item.has_wear() {
        parts.push(durability::percent(item.durability));
    }
    if item.id.is_runic() {
        parts.push(match item.rune {
            Some(_) if item.rune_broken => "Runa distrutta".to_owned(),
            Some(rune) => format!("Runa {}", rune_name(rune)),
            None => "Senza runa".to_owned(),
        });
    }
    (!parts.is_empty()).then(|| parts.join("   "))
}
