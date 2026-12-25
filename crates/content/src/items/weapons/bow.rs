use drago_macros::item;

#[item(
    key = "bow",
    name = "Arco",
    slot = Weapon,
    spells = [Arrow, ArrowRain, PiercingArrow],
)]
pub struct Bow {}
