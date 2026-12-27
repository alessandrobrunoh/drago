use drago_macros::buff;

#[buff(
    key = "explosive",
    name = "Frecce esplosive",
    duration = 6.0,
    arrow_burst = ArrowBurst { radius: 3.0, bonus: 0.2, share: 0.6, damage: 0.0, healing: 0.0, status: None, boosted: false },
)]
pub struct Explosive {}
