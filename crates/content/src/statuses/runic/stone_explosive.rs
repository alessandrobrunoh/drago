use drago_macros::buff;

#[buff(
    key = "runic_stone_explosive",
    name = "Frecce di pietra",
    duration = 15.0,
    arrow_burst = ArrowBurst {
        radius: 5.0,
        shots: 10,
        bonus: 0.0,
        share: 0.0,
        boosted: false,
        damage: 18.0,
        healing: 0.0,
        status: Some(Hampered.lasting(1.0)),
    }
)]
pub struct RunicStoneExplosive {}
