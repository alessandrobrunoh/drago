use drago_macros::spell;

#[spell(
    key = "wood_fever",
    name = "Febbre del bosco",
    cooldown = 18.0,
    cast_time = INSTANT,
    mana = 30.0,
    targeting = Caster,
    look = Rage,
    steps = [hit(Shape::Unit, &[grant(Feverish)])],
)]
pub struct WoodFever {}
