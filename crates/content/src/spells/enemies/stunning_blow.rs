use drago_macros::spell;

#[spell(
    key = "stunning_blow",
    name = "Colpo stordente",
    cooldown = 10.0,
    cast_time = NORMAL,
    mana = 15.0,
    school = Physical,
    targeting = Unit(Hostile),
    range = 2.5,
    look = Slash,
    steps = [hit(Shape::Unit, &[damage(140.0), inflict(Stunned)])],
)]
pub struct StunningBlow {}
