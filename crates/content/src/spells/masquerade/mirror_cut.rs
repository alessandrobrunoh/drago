use drago_macros::spell;

/// Two cuts, the second a moment after the first: stepping back once is not
/// enough.
#[spell(
    key = "mirror_cut",
    name = "Taglio di specchio",
    cooldown = 4.0,
    cast_time = HEAVY,
    mana = 0.0,
    school = Physical,
    targeting = Direction,
    look = Slash,
    steps = [
        hit(cone(3.0, 100.0), &[damage(130.0)]),
        hit(cone(4.2, 60.0), &[damage(130.0), inflict(Wounded)]).after(0.45),
    ],
)]
pub struct MirrorCut {}
