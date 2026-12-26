use drago_macros::item;

#[item(
    key = "plate_helmet",
    name = "Elmo di piastre",
    tier = 1,
    slot = Helmet,
    health = 115.0,
    physical_defence = 12.0,
    magic_defence = 8.0,
    threat = 0.1,
    spells = [Taunt, BattleRoar, Headbutt, LoweredVisor, Rally],
    recipe = [(Ore, 8), (Wood, 2)],
)]
pub struct PlateHelmet {}

#[item(
    key = "plate_helmet_2",
    tier = 2,
    like = PlateHelmet,
    health = 160.0,
    physical_defence = 18.0,
    magic_defence = 12.0
)]
pub struct PlateHelmet2 {}

#[item(
    key = "plate_helmet_3",
    tier = 3,
    like = PlateHelmet,
    health = 215.0,
    physical_defence = 26.0,
    magic_defence = 17.0
)]
pub struct PlateHelmet3 {}
