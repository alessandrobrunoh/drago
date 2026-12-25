use drago_macros::item;

#[item(
    key = "holy_staff",
    name = "Bastone sacro",
    slot = Weapon,
    spells = [Light, Heal, HolyCircle],
)]
pub struct HolyStaff {}
