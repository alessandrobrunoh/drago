use drago_macros::item;

#[item(
    key = "leather_jacket",
    name = "Giacca di cuoio",
    slot = Armor,
    health = 100.0,
    power = 0.1,
    spells = [StoneSkin, Regeneration],
)]
pub struct LeatherJacket {}
