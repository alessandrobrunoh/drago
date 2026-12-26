use drago_macros::spell;

#[spell(
    key = "sky_arrow",
    name = "Freccia del cielo",
    cooldown = 12.0,
    cast_time = NORMAL,
    mana = 20.0,
    school = Physical,
    is_arrow = true,
    targeting = Ground,
    range = 8.0,
    look = Arrow,
    steps = [hit(circle(1.5), &[damage(200.0), inflict(Stunned.lasting(1.2))]).after(0.6)],
)]
pub struct SkyArrow {}
