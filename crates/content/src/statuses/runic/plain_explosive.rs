use drago_macros::buff;

/// Explosive arrows of a weapon without a rune: the arrow itself gains nothing.
#[buff(
    key = "runic_plain_explosive",
    name = "Frecce scoppianti",
    duration = 6.0,
    arrow_burst = ArrowBurst {
        radius: 2.0,
        bonus: 0.0,
        share: 0.2,
        boosted: false,
        damage: 0.0,
        healing: 0.0,
        status: None,
    }
)]
pub struct RunicPlainExplosive {}
