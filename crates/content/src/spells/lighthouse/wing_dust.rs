use drago_macros::spell;

/// Poisons whoever stays in the cloud, and holds back who wants to leave it.
#[spell(
    key = "wing_dust",
    name = "Polvere d'ali",
    cooldown = 11.0,
    cast_time = 0.6,
    mana = 0.0,
    school = Magic,
    targeting = Direction,
    look = Dark,
    steps = repeat::<4>(0.35, cone(6.0, 70.0), &[damage(26.0), inflict(Hampered)]),
)]
pub struct WingDust {}
