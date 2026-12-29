use drago_macros::item;

#[item(
    key = "ash_book",
    name = "Libro delle ceneri",
    weight = 4.0,
    tier = 1,
    slot = Weapon,
    attack = bolts(24.0, 0.9, 7.0, Dark),
    spells = [
        [BlackEmber, Stain, Leech],
        [EvilEye, Hollow, BlackMist, Theft, ShadeChain],
        [TornPage],
    ],
    recipe = [(Ore, 5), (Wood, 5)],
)]
pub struct AshBook {}
