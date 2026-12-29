use drago_macros::item;

#[item(
    key = "hive",
    name = "Alveare",
    weight = 4.0,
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
