use drago_macros::item;

#[item(
    key = "cloth_hood",
    name = "Cappuccio di stoffa",
    tier = 1,
    slot = Helmet,
    health = 40.0,
    mana = 40.0,
    mana_regen = 0.4,
    healing = 0.06,
    physical_defence = 2.0,
    magic_defence = 6.0,
    spells = [Purity, Inspiration, ArcaneShield, KindledMind, LifeThread],
    recipe = [(Wood, 6), (Stone, 1)],
)]
pub struct ClothHood {}
