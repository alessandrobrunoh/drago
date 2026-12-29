use drago_macros::item;

#[item(
    key = "mushroom_staff",
    name = "Fungaia",
    weight = 4.0,
    tier = 1,
    slot = Weapon,
    attack = bolts(29.0, 1.3, 7.0, Leaf),
    spells = [
        [Sprout, Spore, VineWhip],
        [Glade, Brambles, LivingSap, Dandelion, Moss],
        [FairyRing],
    ],
    recipe = [(Ore, 3), (Wood, 8)],
)]
pub struct MushroomStaff {}
