use drago_macros::spell;

#[spell(
    key = "dust_puff",
    name = "Sbuffo di polvere",
    cooldown = 8.0,
    cast_time = NORMAL,
    mana = 10.0,
    school = Magic,
    targeting = Direction,
    look = Dark,
    steps = [hit(cone(2.2, 60.0), &[damage(55.0), inflict(Hampered)])],
)]
pub struct DustPuff {}
