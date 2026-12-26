use drago_macros::spell;

#[spell(
    key = "smoke_step",
    name = "Passo di fumo",
    cooldown = 12.0,
    cast_time = INSTANT,
    motion = dash(4.5, 0.18),
    mana = 25.0,
    school = Physical,
    targeting = Direction,
    look = Dark,
    steps = [first_touched(&[damage(150.0)])],
)]
pub struct SmokeStep {}
