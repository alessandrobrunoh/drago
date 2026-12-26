use drago_macros::spell;

#[spell(
    key = "torn_page",
    name = "Pagina strappata",
    cooldown = 35.0,
    cast_time = NORMAL,
    mana = 50.0,
    school = Magic,
    targeting = Unit(Hostile),
    range = 7.0,
    look = Dark,
    steps = [hit(Shape::Unit, &[damage(280.0), inflict(Terrified), inflict(Silenced)])],
)]
pub struct TornPage {}
