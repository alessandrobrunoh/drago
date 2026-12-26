use drago_macros::spell;

#[spell(
    key = "clean_cut",
    name = "Taglio netto",
    cooldown = 38.0,
    cast_time = NORMAL,
    mana = 50.0,
    school = Physical,
    targeting = Direction,
    look = Slash,
    steps = [hit(cone(3.0, 100.0), &[purge(), damage(330.0)])],
)]
pub struct CleanCut {}
