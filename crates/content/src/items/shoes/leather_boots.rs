use drago_macros::item;

#[item(
    key = "leather_boots",
    name = "Stivali di cuoio",
    slot = Shoes,
    health = 30.0,
    speed = 0.1,
    spells = [Sprint, FrostField],
)]
pub struct LeatherBoots {}
