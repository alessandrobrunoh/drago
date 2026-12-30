use drago_macros::item;

/// A helmet for who is fragile: it can leave the fight for a moment.
#[item(
    key = "ice_helmet",
    name = "Elmo di ghiaccio",
    weight = 1.0,
    tier = 1,
    slot = Helmet,
    health = 40.0,
    mana = 40.0,
    mana_regen = 0.4,
    healing = 0.06,
    physical_defence = 2.0,
    magic_defence = 6.0,
    spells = [IceBlock],
    recipe = [(Wood, 4), (Stone, 3)],
)]
pub struct IceHelmet {}
