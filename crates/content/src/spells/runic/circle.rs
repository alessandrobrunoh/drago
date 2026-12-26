use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

#[spell(
    key = "runic_circle",
    name = "Cerchio runico",
    cooldown = 16.0,
    cast_time = HEAVY,
    mana = 30.0,
    school = Magic,
    range = 7.0,
    targeting = Ground,
    look = Light,
    walk = Still,
    max_targets = 10,
    area_duration = 5.0,
    steps = [
        hit(circle(2.5), &[damage(12.0)]),
        hit(circle(2.5), &[damage(12.0)]).after(1.0),
        hit(circle(2.5), &[damage(12.0)]).after(2.0),
        hit(circle(2.5), &[damage(12.0)]).after(3.0),
        hit(circle(2.5), &[damage(12.0)]).after(4.0),
    ],
)]
pub struct RunicCircle {}

runic_variants!(
    RunicCircle,
    &[
        hit(circle(2.5), &[damage(42.0)]),
        hit(circle(2.5), &[damage(42.0)]).after(1.0),
        hit(circle(2.5), &[damage(42.0)]).after(2.0),
        hit(circle(2.5), &[damage(42.0)]).after(3.0),
        hit(circle(2.5), &[damage(42.0)]).after(4.0),
    ],
    &[
        hit(
            circle(2.5),
            &[pull_to_center(2.0), inflict(Hampered.lasting(2.0))]
        ),
        hit(circle(2.5), &[inflict(Hampered.lasting(2.0))]).after(1.0),
        hit(circle(2.5), &[inflict(Hampered.lasting(2.0))]).after(2.0),
        hit(circle(2.5), &[inflict(Hampered.lasting(2.0))]).after(3.0),
        hit(circle(2.5), &[inflict(Hampered.lasting(2.0))]).after(4.0),
    ],
    &[
        hit(circle(2.5), &[heal(28.0)]),
        hit(circle(2.5), &[heal(28.0)]).after(1.0),
        hit(circle(2.5), &[heal(28.0)]).after(2.0),
        hit(circle(2.5), &[heal(28.0)]).after(3.0),
        hit(circle(2.5), &[heal(28.0)]).after(4.0),
    ]
);
