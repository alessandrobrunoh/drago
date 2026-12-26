use drago_macros::spell;

use crate::{
    definition::Step,
    prelude::{circle, damage, hit},
};

const METEOR: Step = hit(circle(2.0), &[damage(170.0)]);

/// One meteor every 0.4 seconds, at this distance from the aimed point.
const fn meteor(index: usize, x: f32, y: f32) -> Step {
    METEOR.after(0.4 * (index + 1) as f32).moved(x, y)
}

#[spell(
    key = "meteor_rain",
    name = "Pioggia di meteore",
    cooldown = 18.0,
    cast_time = SLOW,
    mana = 40.0,
    school = Magic,
    targeting = Ground,
    range = 12.0,
    look = Fire,
    steps = [
        meteor(0, 0.0, 0.0),
        meteor(1, 3.0, -1.0),
        meteor(2, -1.0, 3.0),
        meteor(3, -3.0, -1.5),
        meteor(4, 1.5, -3.5),
    ],
)]
pub struct MeteorRain {}
