use drago_macros::spell;

#[spell(
    key = "gust",
    name = "Folata",
    cooldown = 18.0,
    cast_time = INSTANT,
    mana = 20.0,
    targeting = Caster,
    look = Frost,
    steps = [hit(circle(3.0), &[push(3.0)])],
)]
pub struct Gust {}
