use drago_macros::spell;

#[spell(
    key = "lava_flow",
    name = "Colata",
    cooldown = 36.0,
    cast_time = HEAVY,
    mana = 50.0,
    school = Magic,
    targeting = Direction,
    look = Fire,
    steps = [hit(line(7.0, 1.8), &[damage(480.0), inflict(Burning.lasting(3.0))])],
)]
pub struct LavaFlow {}
