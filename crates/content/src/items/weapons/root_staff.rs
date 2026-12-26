use drago_macros::item;

#[item(
    key = "root_staff",
    name = "Bastone di radici",
    tier = 1,
    slot = Weapon,
    attack = bolts(18.0, 1.1, 7.0, Leaf),
    spells = [
        [Sprout, Spore, VineWhip],
        [Glade, Brambles, LivingSap, Dandelion, Moss],
        [GreatOak],
    ],
    recipe = [(Ore, 2), (Wood, 9)],
)]
pub struct RootStaff {}

#[item(
    key = "root_staff_2",
    tier = 2,
    like = RootStaff,
    attack = bolts(22.0, 1.1, 7.0, Leaf),
    healing = 0.1
)]
pub struct RootStaff2 {}

#[item(
    key = "root_staff_3",
    tier = 3,
    like = RootStaff,
    attack = bolts(27.0, 1.1, 7.0, Leaf),
    healing = 0.22
)]
pub struct RootStaff3 {}
