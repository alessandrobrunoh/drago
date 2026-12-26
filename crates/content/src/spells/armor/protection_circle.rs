use drago_macros::spell;

#[spell(
    key = "protection_circle",
    name = "Cerchio di protezione",
    cooldown = 28.0,
    cast_time = INSTANT,
    mana = 30.0,
    targeting = Ground,
    range = 5.0,
    look = Stone,
    steps = repeat::<10>(0.5, circle(3.0), &[grant(Guarded)]),
)]
pub struct ProtectionCircle {}
