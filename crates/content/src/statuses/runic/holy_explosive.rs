use drago_macros::buff;

#[buff(
    key = "runic_holy_explosive",
    name = "Frecce sacre",
    duration = 15.0,
    arrow_burst = ArrowBurst {
        radius: 5.0,
        shots: 10,
        bonus: 0.0,
        share: 0.0,
        boosted: false,
        damage: 0.0,
        healing: 45.0,
        status: None,
    }
)]
pub struct RunicHolyExplosive {}
