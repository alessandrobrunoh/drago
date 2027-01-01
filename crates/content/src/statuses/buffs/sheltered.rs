use drago_macros::buff;

/// Inside the bubble. It lasts just past the next pulse, so it ends soon after
/// one leaves.
#[buff(
    key = "sheltered",
    name = "Nella bolla",
    duration = 0.7,
    physical_defence = 0.6,
    magic_defence = 0.6,
    heal_taken = 0.3
)]
pub struct Sheltered {}
