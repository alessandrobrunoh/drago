use drago_macros::spell;

#[spell(
    key = "war_cry",
    name = "Grido di guerra",
    cooldown = 25.0,
    cast_time = INSTANT,
    mana = 20.0,
    targeting = Caster,
    look = Rage,
    steps = [hit(Shape::Unit, &[grant(Enraged)])],
)]
pub struct WarCry {}
