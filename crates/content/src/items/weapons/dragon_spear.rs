use drago_macros::item;

/// Found only in the dragon's chest.
#[item(
    key = "dragon_spear",
    name = "Lancia del drago",
    slot = Weapon,
    power = 0.25,
    spells = [Claw, Scales, FireBreath],
)]
pub struct DragonSpear {}
