use drago_macros::debuff;

/// The same name as `Burning`, so they share their levels: it only lacks the
/// damage dealt at once.
#[debuff(
    key = "runic_burning",
    name = "Bruciatura",
    duration = 4.0,
    school = Magic,
    tick = [damage(10.0)],
    max_stacks = 3
)]
pub struct RunicBurning {}
