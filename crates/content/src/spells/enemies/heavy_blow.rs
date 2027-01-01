use drago_macros::spell;

#[spell(
    key = "heavy_blow",
    name = "Colpo pesante",
    cooldown = ENEMY_RHYTHM,
    cast_time = QUICK,
    mana = 0.0,
    school = Physical,
    targeting = Unit(Hostile),
    range = 2.5,
    look = Stone,
    threat = 200.0,
    steps = [hit(Shape::Unit, &[damage(60.0), inflict(Weakened)])],
)]
pub struct HeavyBlow {}
