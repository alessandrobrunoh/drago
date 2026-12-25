use drago_macros::buff;

#[buff(key = "scaled", name = "Scaglie", duration = 5.0, taken = -0.3)]
pub struct Scaled {}

#[buff(key = "enraged", name = "Furia", duration = 6.0, dealt = 0.25)]
pub struct Enraged {}

#[buff(key = "hardened", name = "Pietra", duration = 4.0, taken = -0.4)]
pub struct Hardened {}

#[buff(key = "hasted", name = "Rapido", duration = 3.0, speed = 0.6)]
pub struct Hasted {}
