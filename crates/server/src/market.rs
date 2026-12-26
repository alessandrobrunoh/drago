//! The markets between the world and the database.

use drago_rules::market::trade::{Exchange, MarketChanges};

use crate::{people::Expected, storage::number};

/// What to save of the markets. Who is about to enter was already read from the
/// database: their Gold goes in both places.
pub(crate) fn changes(exchange: &mut Exchange, expected: &mut Expected) -> MarketChanges {
    if !exchange.has_changes() {
        return MarketChanges::default();
    }
    let changes = exchange.take_changes(|item| {
        number(std::iter::once(item));
    });
    for (person, gold) in &changes.credits {
        expected.pay(*person, *gold);
    }
    changes
}
