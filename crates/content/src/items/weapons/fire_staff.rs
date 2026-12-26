use drago_macros::item;

#[item(
    key = "fire_staff",
    name = "Bastone di fuoco",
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

#[item(
    key = "fire_staff_2",
    tier = 2,
    like = FireStaff,
    attack = bolts(38.0, 1.1, 7.0, Fire),
    damage = 0.08
)]
pub struct FireStaff2 {}

#[item(
    key = "fire_staff_3",
    tier = 3,
    like = FireStaff,
    attack = bolts(46.0, 1.1, 7.0, Fire),
    damage = 0.17
)]
pub struct FireStaff3 {}
