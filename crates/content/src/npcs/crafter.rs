use drago_macros::npc;

/// Asks for the materials of the recipe.
#[npc(
    key = "crafter",
    name = "Bruna",
    trade = "Artigiana, con materiali",
    is_free = false
)]
pub struct Crafter {}
