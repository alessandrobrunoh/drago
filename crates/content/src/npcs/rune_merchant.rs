use drago_macros::npc;

/// The only one who has new runes, all at the same price.
#[npc(
    key = "rune_merchant",
    name = "Agata",
    trade = "Vende rune",
    service = SellsRunes
)]
pub struct RuneMerchant {}
