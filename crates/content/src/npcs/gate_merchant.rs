use drago_macros::npc;

/// Next to the south gate, with the same orders as the other merchant.
#[npc(key = "gate_merchant", name = "Livia", trade = "Mercato", opens = Market)]
pub struct GateMerchant {}
