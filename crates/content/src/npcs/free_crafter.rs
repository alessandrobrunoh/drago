use drago_macros::npc;

/// Asks for nothing, to try every item at once. It must leave the city before
/// the game opens to everybody.
#[npc(
    key = "free_crafter",
    name = "Oreste",
    trade = "Artigiano, gratis",
    is_free = true
)]
pub struct FreeCrafter {}
