use drago_macros::debuff;

#[debuff(key = "blinded", name = "Accecato", duration = 3.0, dealt = -0.4)]
pub struct Blinded {}
