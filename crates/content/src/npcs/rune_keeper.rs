use drago_macros::npc;

/// Destroys the rune of a weapon and sets a new one that the player brought.
#[npc(
    key = "rune_keeper",
    name = "Selce",
    trade = "Cambia rune",
    service = ChangesRunes
)]
pub struct RuneKeeper {}
