use drago_macros::item;

#[item(
    key = "hive",
    name = "Alveare",
    tier = 1,
    slot = Weapon,
    attack = bolts(21.0, 0.9, 7.0, Leaf),
    spells = [
        [Sprout, Spore, VineWhip],
        [Glade, Brambles, LivingSap, Dandelion, Moss],
        [Swarm],
    ],
    recipe = [(Ore, 4), (Wood, 6)],
)]
pub struct Hive {}

#[item(
    key = "hive_2",
    tier = 2,
    like = Hive,
    attack = bolts(27.0, 0.9, 7.0, Leaf),
    healing = 0.1
)]
pub struct Hive2 {}

#[item(
    key = "hive_3",
    tier = 3,
    like = Hive,
    attack = bolts(32.0, 0.9, 7.0, Leaf),
    healing = 0.22
)]
pub struct Hive3 {}
