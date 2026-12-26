use drago_macros::spell;

#[spell(
    key = "skewer",
    name = "Infilzata",
    cooldown = 13.0,
    cast_time = NORMAL,
    mana = 25.0,
    school = Physical,
    targeting = Direction,
    look = Slash,
    steps = [hit(line(4.5, 0.8), &[damage(115.0), pull(2.0), inflict(Wounded)])],
)]
pub struct Skewer {}
