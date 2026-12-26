use drago_macros::debuff;

#[debuff(
    key = "pierced",
    name = "Difesa spezzata",
    duration = 5.0,
    physical_defence = -0.5,
    magic_defence = -0.5,
    // Without this it would do nothing to who wears little.
    taken = 0.15,
)]
pub struct Pierced {}
