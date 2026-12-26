use drago_macros::spell;

#[spell(
    key = "acid_vial",
    name = "Fiala acida",
    cooldown = 16.0,
    cast_time = NORMAL,
    mana = 30.0,
    school = Physical,
    targeting = Ground,
    range = 7.0,
    look = Leaf,
    steps = repeat::<6>(0.5, circle(2.0), &[damage(18.0), inflict(Pierced.lasting(1.5))]),
)]
pub struct AcidVial {}
