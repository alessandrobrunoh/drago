use drago_macros::buff;

#[buff(
    key = "runic_stone_explosive",
    name = "Frecce runiche di pietra",
    duration = 6.0,
    arrow_burst = ArrowBurst {
        radius: 2.0,
        bonus: 0.0,
        share: 0.0,
        boosted: false,
        damage: 15.0,
        healing: 0.0,
        status: Some(RunicSlowed15.lasting(1.0)),
    }
)]
pub struct RunicStoneExplosive {}
