use drago_macros::buff;

/// What keeps a tank on its feet: it grows with the blows it lands.
#[buff(
    key = "stoneguard",
    name = "Corazza di pietra",
    duration = 6.0,
    taken = -0.1,
    max_stacks = 3
)]
pub struct Stoneguard {}
