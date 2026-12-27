use drago_macros::spell;

#[spell(
    key = "protection_circle",
    name = "Cerchio di protezione",
    cooldown = 35.0,
    cast_time = INSTANT,
    mana = 30.0,
    targeting = Ground,
    range = 5.0,
    look = Stone,
    max_targets = 10,
    steps = repeat::<10>(0.5, circle(3.0), &[grant(Guarded), grant(CircleWard)]),
)]
pub struct ProtectionCircle {}
