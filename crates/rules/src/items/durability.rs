//! How worn an item is, in hundredths of a percentage.

/// A new or repaired item.
pub const FULL: u16 = 10_000;
/// It never goes below this, and here the item does nothing any more.
pub const SPENT: u16 = 100;
/// Below this the rune of a weapon breaks, and no rune can be put on it.
pub const RUNE_BREAKS: u16 = 1_500;
/// Lost in a minute of fighting.
pub const WEAR: u16 = 15;
/// Seconds of fighting that one [`WEAR`] pays for.
pub const WEAR_EVERY: f32 = 60.0;
/// Its owner is told when the durability goes below each of these.
pub const WARNINGS: [u16; 3] = [2_500, RUNE_BREAKS, 500];
/// Below this the player reads the tenths too.
const PRECISE: u16 = WARNINGS[0];

/// The lowest warning that was passed going from `before` to `after`.
pub fn warning_passed(before: u16, after: u16) -> Option<u16> {
    WARNINGS
        .into_iter()
        .rev()
        .find(|level| before >= *level && after < *level)
}

/// As the player reads it. Cut, never rounded up: a threshold is not shown
/// before it is reached again.
pub fn percent(durability: u16) -> String {
    if durability < PRECISE {
        format!("{},{}%", durability / 100, durability % 100 / 10)
    } else {
        format!("{}%", durability / 100)
    }
}
