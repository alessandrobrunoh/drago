use drago_macros::buff;

#[buff(
    key = "runic_fire_explosive",
    name = "Frecce incendiarie",
    duration = 15.0,
    arrow_burst = ArrowBurst {
        radius: 5.0,
        shots: 10,
        bonus: 0.0,
        share: 0.0,
        boosted: false,
        damage: 50.0,
        healing: 0.0,
        status: None,
    }
)]
pub struct RunicFireExplosive {}
