use drago_macros::npc;

/// Behind the houses, far from the gates.
#[npc(
    key = "smuggler",
    name = "Corvo",
    trade = "Mercato nero",
    opens = BlackMarket
)]
pub struct Smuggler {}
