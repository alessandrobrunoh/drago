use drago_macros::debuff;

#[debuff(
    key = "burning",
    name = "Bruciatura",
    duration = 4.0,
    school = Magic,
    on_apply = [damage(5.0)],
    tick = [damage(6.0)],
    max_stacks = 3,
    cleansable = true,
)]
pub struct Burning {}
