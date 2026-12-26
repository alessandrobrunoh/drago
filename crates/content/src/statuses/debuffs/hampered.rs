use drago_macros::debuff;

#[debuff(key = "hampered", name = "Rallentato", duration = 2.0, speed = -0.3)]
pub struct Hampered {}
