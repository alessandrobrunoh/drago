use drago_macros::spell;

#[spell(
    key = "cub_claw",
    name = "Artigliata del cucciolo",
    cooldown = 1.6,
    cast_time = 0.2,
    targeting = Direction,
    look = Slash,
    steps = [hit(cone(2.6, 70.0), &[damage(40.0)])],
)]
pub struct CubClaw {}
