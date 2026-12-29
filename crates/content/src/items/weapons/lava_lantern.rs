use drago_macros::item;

#[item(
    key = "lava_lantern",
    name = "Lanterna di lava",
    weight = 4.0,
    tier = 1,
    slot = Weapon,
    attack = bolts(31.0, 1.1, 7.0, Fire),
    spells = [
        [Fireball, FirePool, Spark],
        [FireWall, FireTongue, EmberMantle, FlareUp, FireLeap],
        [BrokenLantern],
    ],
    recipe = [(Ore, 6), (Wood, 5)],
)]
pub struct LavaLantern {}
