use drago_macros::spell;

#[spell(
    key = "reflection",
    name = "Riflesso",
    cooldown = 36.0,
    cast_time = NORMAL,
    mana = 50.0,
    targeting = Caster,
    look = Frost,
    steps = [hit(circle(4.0), &[grant(Warded.shielding(160.0)), grant(Thorny)])],
)]
pub struct Reflection {}
