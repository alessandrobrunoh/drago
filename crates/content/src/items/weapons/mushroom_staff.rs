use drago_macros::item;

#[item(
    key = "mushroom_staff",
    name = "Fungaia",
    tier = 1,
    slot = Weapon,
    attack = bolts(21.0, 1.3, 7.0, Leaf),
    spells = [
        [Sprout, Spore, VineWhip],
        [Glade, Brambles, LivingSap, Dandelion, Moss],
        [FairyRing],
    ],
    recipe = [(Ore, 3), (Wood, 8)],
)]
pub struct MushroomStaff {}

#[item(
    key = "mushroom_staff_2",
    tier = 2,
    like = MushroomStaff,
    attack = bolts(26.0, 1.3, 7.0, Leaf),
    healing = 0.1
)]
pub struct MushroomStaff2 {}

#[item(
    key = "mushroom_staff_3",
    tier = 3,
    like = MushroomStaff,
    attack = bolts(32.0, 1.3, 7.0, Leaf),
    healing = 0.22
)]
pub struct MushroomStaff3 {}
