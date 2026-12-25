use drago_macros::enemy;

#[enemy(
    key = "archer",
    name = "Arciere scheletro",
    health = 220.0,
    power = 0.6,
    speed = 3.0,
    spells = [Arrow],
)]
pub struct Archer {}
