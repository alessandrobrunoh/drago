use drago_macros::item;

#[item(
    key = "lava_lantern",
    name = "Lanterna di lava",
    tier = 1,
    slot = Weapon,
    attack = bolts(22.0, 1.1, 7.0, Fire),
    spells = [
        [Fireball, FirePool, Spark],
        [FireWall, FireTongue, EmberMantle, FlareUp, FireLeap],
        [BrokenLantern],
    ],
    recipe = [(Ore, 6), (Wood, 5)],
)]
pub struct LavaLantern {}

#[item(
    key = "lava_lantern_2",
    tier = 2,
    like = LavaLantern,
    attack = bolts(27.0, 1.1, 7.0, Fire),
    damage = 0.08
)]
pub struct LavaLantern2 {}

#[item(
    key = "lava_lantern_3",
    tier = 3,
    like = LavaLantern,
    attack = bolts(33.0, 1.1, 7.0, Fire),
    damage = 0.17
)]
pub struct LavaLantern3 {}
