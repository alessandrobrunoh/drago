use drago_macros::spell;

#[spell(
    key = "chord",
    name = "Accordo",
    cooldown = 40.0,
    cast_time = NORMAL,
    mana = 50.0,
    school = Physical,
    targeting = Direction,
    look = Arrow,
    steps = [
        hit(cone(6.0, 60.0), &[damage(110.0)]),
        hit(cone(6.0, 60.0), &[damage(110.0)]).after(0.3),
        hit(cone(6.0, 60.0), &[damage(110.0), inflict(Rooted.lasting(1.5))]).after(0.6),
    ],
)]
pub struct Chord {}
