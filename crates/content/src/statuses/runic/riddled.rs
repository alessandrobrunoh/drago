use drago_macros::debuff;

/// The holes that the piercing arrow leaves in an armour.
#[debuff(
    key = "riddled",
    name = "Crivellato",
    duration = 5.0,
    physical_defence = -0.03,
    magic_defence = -0.03,
    max_stacks = 3
)]
pub struct Riddled {}
