use drago_macros::debuff;

#[debuff(key = "wounded", name = "Ferita aperta", duration = 4.0, heal_taken = -0.4)]
pub struct Wounded {}
