use drago_macros::npc;

/// In the middle of the city: the nearest, and the one who asks for more.
#[npc(key = "merchant", name = "Ezio", trade = "Mercato", opens = Market)]
pub struct Merchant {}
