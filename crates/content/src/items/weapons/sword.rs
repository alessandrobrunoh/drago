use drago_macros::item;

#[item(
    key = "sword",
    name = "Spada",
    slot = Weapon,
    spells = [Slash, StunningBlow, Whirlwind],
)]
pub struct Sword {}
