use drago_macros::debuff;

#[debuff(key = "silenced", name = "Silenzio", duration = 1.5, silence = true)]
pub struct Silenced {}
