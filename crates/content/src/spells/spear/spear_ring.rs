use drago_macros::spell;

#[spell(
    key = "spear_ring",
    name = "Cerchio di lance",
    cooldown = 14.0,
    cast_time = NORMAL,
    mana = 25.0,
    school = Physical,
    targeting = Caster,
    look = Stone,
    steps = [hit(circle(2.5), &[damage(100.0), push(2.5)])],
)]
pub struct SpearRing {}
