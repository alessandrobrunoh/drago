use drago_macros::item;

#[item(
    key = "fire_staff",
    name = "Bastone di fuoco",
    weight = 4.0,
    tier = 1,
    slot = Weapon,
    attack = bolts(31.0, 1.1, 7.0, Fire),
    spells = [
        [Fireball, FirePool, Spark],
        [FireWall, FireTongue, EmberMantle, FlareUp, FireLeap],
        [Meteor],
    ],
    recipe = [(Ore, 4), (Wood, 7)],
)]
pub struct FireStaff {}
