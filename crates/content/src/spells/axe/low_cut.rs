use drago_macros::spell;

#[spell(
    key = "low_cut",
    name = "Taglio basso",
    cooldown = 14.0,
    cast_time = NORMAL,
    mana = 25.0,
    school = Physical,
    targeting = Direction,
    look = Slash,
    steps = [hit(cone(2.75, 100.0), &[damage(45.0), inflict(Rooted.lasting(1.2))])],
)]
pub struct LowCut {}
