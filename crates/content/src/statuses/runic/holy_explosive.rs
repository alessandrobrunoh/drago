use drago_macros::buff;

#[buff(
    key = "runic_holy_explosive",
    name = "Frecce runiche sacre",
    duration = 6.0,
    arrow_burst = ArrowBurst {
        radius: 2.0,
        bonus: 0.0,
        share: 0.0,
        boosted: false,
        damage: 0.0,
        healing: 15.0,
        status: None,
    }
)]
pub struct RunicHolyExplosive {}
