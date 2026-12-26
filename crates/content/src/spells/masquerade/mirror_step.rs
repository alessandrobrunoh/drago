use drago_macros::spell;

/// Into a mirror and out of another. The one it comes out of breaks a moment
/// later.
#[spell(
    key = "mirror_step",
    name = "Passo nello specchio",
    cooldown = 7.0,
    cast_time = NORMAL,
    motion = blink(5.0),
    mana = 0.0,
    school = Magic,
    targeting = Direction,
    look = Dark,
    steps = [hit(circle(2.0), &[damage(110.0), inflict(Hampered)]).after(0.6)],
)]
pub struct MirrorStep {}
