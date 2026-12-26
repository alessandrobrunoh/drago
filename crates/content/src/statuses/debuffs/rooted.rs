use drago_macros::debuff;

#[debuff(key = "rooted", name = "Radici", duration = 2.0, root = true)]
pub struct Rooted {}
