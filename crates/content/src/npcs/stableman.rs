use drago_macros::npc;

/// Who dies loses the horse too, and buys another one here.
#[npc(
    key = "stableman",
    name = "Tullio",
    trade = "Stalliere",
    sells = [(Horse, 200)],
)]
pub struct Stableman {}
