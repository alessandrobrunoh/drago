use drago_macros::spell;

#[spell(
    key = "cub_claw",
    name = "Artigliata del cucciolo",
    mana = 0.0,
    cooldown = 1.6,
    cast_time = QUICK,
    school = Physical,
    targeting = Direction,
    look = Slash,
    steps = [hit(cone(2.6, 70.0), &[damage(75.0)])],
)]
pub struct CubClaw {}
