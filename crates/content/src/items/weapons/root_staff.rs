use drago_macros::item;

#[item(
    key = "root_staff",
    name = "Bastone di radici",
    weight = 4.0,
    tier = 1,
    slot = Weapon,
    attack = bolts(25.0, 1.1, 7.0, Leaf),
    spells = [
        [Sprout, Spore, VineWhip],
        [Glade, Brambles, LivingSap, Dandelion, Moss],
        [GreatOak],
    ],
    recipe = [(Ore, 2), (Wood, 9)],
)]
pub struct RootStaff {}
