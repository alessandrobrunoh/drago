use drago_macros::spell;

#[spell(
    key = "purify",
    name = "Purificazione",
    cooldown = 20.0,
    cast_time = INSTANT,
    mana = 20.0,
    targeting = Caster,
    look = Light,
    steps = [hit(Shape::Unit, &[cleanse(), grant(Lucid)])],
)]
pub struct Purify {}
