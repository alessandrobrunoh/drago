use drago_macros::buff;

/// The potion of stone. The defences are a share of what is worn, so a little is
/// cut from the damage too: who wears nothing gets something.
#[buff(
    key = "stone_drunk",
    name = "Pelle di roccia",
    duration = 12.0,
    physical_defence = 0.5,
    magic_defence = 0.5,
    taken = -0.1
)]
pub struct StoneDrunk {}
