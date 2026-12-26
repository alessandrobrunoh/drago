use drago_macros::item;

#[item(
    key = "brazier",
    name = "Braciere",
    tier = 1,
    slot = Weapon,
    attack = bolts(22.0, 1.1, 7.0, Fire),
    spells = [
        [Fireball, FirePool, Spark],
        [FireWall, FireTongue, EmberMantle, FlareUp, FireLeap],
        [EmberShower],
    ],
    recipe = [(Ore, 8), (Wood, 3)],
)]
pub struct Brazier {}

#[item(
    key = "brazier_2",
    tier = 2,
    like = Brazier,
    attack = bolts(27.0, 1.1, 7.0, Fire),
    damage = 0.08
)]
pub struct Brazier2 {}

#[item(
    key = "brazier_3",
    tier = 3,
    like = Brazier,
    attack = bolts(33.0, 1.1, 7.0, Fire),
    damage = 0.17
)]
pub struct Brazier3 {}
