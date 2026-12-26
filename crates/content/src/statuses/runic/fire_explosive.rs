use drago_macros::buff;

#[buff(
    key = "runic_fire_explosive",
    name = "Frecce runiche incendiarie",
    duration = 6.0,
    arrow_burst = ArrowBurst {
        radius: 2.0,
        bonus: 0.2,
        share: 0.5,
        boosted: true,
        damage: 0.0,
        healing: 0.0,
        status: None,
    }
)]
pub struct RunicFireExplosive {}
