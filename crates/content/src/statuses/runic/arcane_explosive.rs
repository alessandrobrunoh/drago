use drago_macros::buff;

#[buff(
    key = "runic_arcane_explosive",
    name = "Frecce arcane",
    duration = 15.0,
    arrow_burst = ArrowBurst {
        radius: 5.0,
        shots: 10,
        bonus: 0.0,
        share: 0.0,
        boosted: false,
        damage: 15.0,
        healing: 0.0,
        status: Some(ArcaneMark.lasting(3.0)),
    }
)]
pub struct RunicArcaneExplosive {}
