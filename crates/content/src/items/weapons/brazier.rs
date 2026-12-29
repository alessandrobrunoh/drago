use drago_macros::item;

#[item(
    key = "brazier",
    name = "Braciere",
    weight = 4.0,
    tier = 1,
    slot = Weapon,
    attack = bolts(31.0, 1.1, 7.0, Fire),
    spells = [
        [Fireball, FirePool, Spark],
        [FireWall, FireTongue, EmberMantle, FlareUp, FireLeap],
        [EmberShower],
    ],
    recipe = [(Ore, 8), (Wood, 3)],
)]
pub struct Brazier {}
