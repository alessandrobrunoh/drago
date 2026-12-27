/// What somebody of the city does with runes and wear, instead of crafting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NpcService {
    /// Sells the runes, all at the same price.
    SellsRunes,
    /// Puts a new rune on a weapon in place of the old one.
    ChangesRunes,
    /// Brings weapons and clothes back to 100%, asking a fee over the price:
    /// a percentage.
    Repairs { fee: u32 },
}
