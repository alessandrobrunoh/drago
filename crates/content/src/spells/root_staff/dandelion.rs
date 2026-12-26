use drago_macros::spell;

#[spell(
    key = "dandelion",
    name = "Soffione",
    cooldown = 16.0,
    cast_time = QUICK,
    mana = 25.0,
    targeting = Caster,
    look = Leaf,
    steps = [hit(circle(4.0), &[push(3.0), grant(Tailwind)])],
)]
pub struct Dandelion {}
