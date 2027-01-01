use drago_macros::spell;

#[spell(
    key = "slash",
    name = "Fendente",
    cooldown = ENEMY_RHYTHM,
    cast_time = QUICK,
    mana = 0.0,
    school = Physical,
    targeting = Direction,
    look = Slash,
    steps = [hit(cone(2.5, 90.0), &[damage(85.0)])],
)]
pub struct Slash {}
