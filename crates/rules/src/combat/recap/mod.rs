//! What brought a player down. The server keeps the totals of each opponent and
//! spell, and tells them only to who fell, only when they fall.

mod damage_ledger;
mod damage_recap;
mod ledger_foe;
mod ledger_spell;
mod recap_reader;
mod recap_row;
mod recap_spell;
mod recap_totals;
mod record;
mod tally;
mod write;

pub use damage_ledger::DamageLedger;
pub use damage_recap::DamageRecap;
pub(crate) use recap_reader::RecapReader;
pub use recap_row::RecapRow;
pub use recap_spell::RecapSpell;
pub use recap_totals::RecapTotals;
pub(crate) use record::record_tallies;
pub(crate) use tally::Tally;
pub(crate) use write::write_recaps;
