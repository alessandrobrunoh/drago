use drago_macros::spell;

#[spell(
    key = "hunter_step",
    name = "Passo del cacciatore",
    cooldown = 14.0,
    cast_time = INSTANT,
    motion = dash(3.5, 0.2),
    mana = 20.0,
    targeting = Direction,
    look = Leaf,
    // On the caster, as soon as the dash ends.
    steps = [hit(Shape::Unit, &[grant(Hasted.lasting(2.0))]).after(0.2)],
)]
pub struct HunterStep {}
