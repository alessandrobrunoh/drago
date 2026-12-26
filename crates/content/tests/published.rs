//! What saved games depend on. The server refuses characters with items that it
//! does not know, so what is here can grow but never change.

use drago_content::{
    ActorKind, ItemId, SpellId, StatusId,
    definition::{ItemSpells, Slot},
};

/// Items in the saved games, with the spells to choose from in order: the
/// choice is saved as a place in that list. A new item goes at the end.
const PUBLISHED: [(&str, &str, &[&str]); 13] = [
    ("sword", "weapon", &[]),
    ("bow", "weapon", &[]),
    ("holy_staff", "weapon", &[]),
    ("dragon_spear", "weapon", &[]),
    ("leather_helmet", "helmet", &["purify", "war_cry"]),
    ("plate_helmet", "helmet", &["purify", "war_cry"]),
    ("leather_jacket", "armor", &["stone_skin", "regeneration"]),
    ("plate_armor", "armor", &["stone_skin", "regeneration"]),
    ("leather_boots", "shoes", &["sprint", "frost_field"]),
    ("plate_boots", "shoes", &["sprint", "frost_field"]),
    ("horse", "mount", &[]),
    ("frost_wolf", "mount", &[]),
    ("vharok_cub", "mount", &[]),
];

#[test]
fn published_items_never_change() {
    for (key, slot, choices) in PUBLISHED {
        let item = ItemId::from_key(key).unwrap_or_else(|| panic!("{key} is gone"));
        let def = item.def();
        assert_eq!(def.slot.key(), slot, "{key}");
        if let ItemSpells::One(spells) = def.spells {
            assert_eq!(spells.map(SpellId::key), *choices, "{key}");
        }
    }
    for item in ItemId::ALL {
        assert!(
            PUBLISHED.iter().any(|(key, ..)| *key == item.key()),
            "add {} to the list of what is published",
            item.key()
        );
    }
}

#[test]
fn slots_never_change() {
    assert_eq!(
        Slot::ALL.map(Slot::key),
        ["weapon", "helmet", "armor", "shoes", "mount"]
    );
}

#[test]
fn keys_lead_back_to_their_entry() {
    for id in SpellId::ALL {
        assert_eq!(SpellId::from_key(id.key()), Some(id));
    }
    for id in StatusId::ALL {
        assert_eq!(StatusId::from_key(id.key()), Some(id));
    }
    for id in ItemId::ALL {
        assert_eq!(ItemId::from_key(id.key()), Some(id));
    }
    for id in ActorKind::ALL {
        assert_eq!(ActorKind::from_key(id.key()), Some(id));
    }
    assert_eq!(ItemId::from_key("nothing"), None);
}
