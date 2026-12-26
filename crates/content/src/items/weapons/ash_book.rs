use drago_macros::item;

#[item(
    key = "ash_book",
    name = "Libro delle ceneri",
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

#[item(
    key = "ash_book_2",
    tier = 2,
    like = AshBook,
    attack = bolts(29.0, 0.9, 7.0, Dark),
    damage = 0.08
)]
pub struct AshBook2 {}

#[item(
    key = "ash_book_3",
    tier = 3,
    like = AshBook,
    attack = bolts(36.0, 0.9, 7.0, Dark),
    damage = 0.17
)]
pub struct AshBook3 {}
