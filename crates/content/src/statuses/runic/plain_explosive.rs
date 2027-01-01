use drago_macros::buff;

/// Explosive arrows of a weapon without a rune.
#[buff(
    key = "runic_plain_explosive",
    name = "Frecce esplosive",
    duration = 15.0,
    arrow_burst = ArrowBurst {
        radius: 5.0,
        shots: 10,
        bonus: 0.0,
        share: 0.0,
        boosted: false,
        damage: 20.0,
        healing: 0.0,
        status: None,
    }
)]
pub struct RunicPlainExplosive {}
