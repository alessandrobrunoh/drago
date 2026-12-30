use drago_macros::buff;

#[buff(
    key = "runic_arcane_explosive",
    name = "Frecce arcane",
    duration = 6.0,
    arrow_burst = ArrowBurst {
        radius: 2.0,
        bonus: 0.0,
        share: 0.0,
        boosted: false,
        damage: 10.0,
        healing: 0.0,
        status: Some(ArcaneMark),
    }
)]
pub struct RunicArcaneExplosive {}
