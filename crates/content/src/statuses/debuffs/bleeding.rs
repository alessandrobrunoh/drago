use drago_macros::debuff;

#[debuff(
    key = "bleeding",
    name = "Sanguinante",
    duration = 4.0,
    school = Physical,
    tick = [damage(5.0)],
    max_stacks = 3,
)]
pub struct Bleeding {}
