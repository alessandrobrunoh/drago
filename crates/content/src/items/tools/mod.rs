//! What makes gathering faster, one for each source of materials. The better
//! materials cannot be gathered without: see `needs_tool`. No recipe asks for
//! ore: it is the rarest, and nobody should need it for the first pickaxe.

pub mod axe;
pub mod mallet;
pub mod pickaxe;
