use drago_macros::spell;

#[spell(
    key = "forge_gust",
    name = "Soffio di fucina",
    cooldown = 38.0,
    cast_time = HEAVY,
    mana = 50.0,
    school = Magic,
    targeting = Direction,
    look = Fire,
    steps = [hit(cone(5.5, 75.0), &[damage(270.0), push(5.0), inflict(Burning)])],
)]
pub struct ForgeGust {}
