use drago_macros::spell;

#[spell(
    key = "fairy_ring",
    name = "Cerchio di funghi",
    cooldown = 36.0,
    cast_time = NORMAL,
    mana = 50.0,
    school = Magic,
    targeting = Ground,
    range = 8.0,
    look = Leaf,
    steps = [
        hit(circle(3.5), &[heal(125.0)]),
        hit(circle(3.0), &[damage(175.0)]).after(1.5),
    ],
)]
pub struct FairyRing {}
