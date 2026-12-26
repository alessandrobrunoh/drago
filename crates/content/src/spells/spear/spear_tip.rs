use drago_macros::spell;

#[spell(
    key = "spear_tip",
    name = "Punta",
    cooldown = RHYTHM,
    cast_time = QUICK,
    mana = 0.0,
    school = Physical,
    targeting = Direction,
    look = Slash,
    steps = [hit(line(4.0, 0.6), &[damage(80.0)])],
)]
pub struct SpearTip {}
