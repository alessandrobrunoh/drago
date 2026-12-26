use drago_macros::debuff;

#[debuff(key = "stunned", name = "Stordito", duration = 1.5, stun = true)]
pub struct Stunned {}

#[debuff(key = "knocked", name = "Travolto", duration = 1.0, stun = true)]
pub struct Knocked {}

#[debuff(key = "exposed", name = "Scoperto", duration = 5.0, taken = 0.2)]
pub struct Exposed {}

#[debuff(key = "burned", name = "Ustione", duration = 6.0, taken = 0.1)]
pub struct Burned {}

#[debuff(key = "cursed", name = "Maledetto", duration = 5.0, taken = 0.2)]
pub struct Cursed {}

#[debuff(key = "chilled", name = "Gelato", duration = 3.0, speed = -0.4)]
pub struct Chilled {}

#[debuff(key = "staggered", name = "Sbilanciato", duration = 2.5, speed = -0.35)]
pub struct Staggered {}

#[debuff(key = "terrified", name = "Atterrito", duration = 6.0, taken = 0.25)]
pub struct Terrified {}
