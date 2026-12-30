use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

// The cone strikes once the dash is over.
#[spell(
    key = "runic_thrust",
    name = "Affondo",
    cooldown = 4.0,
    cast_time = INSTANT,
    mana = 0.0,
    school = Physical,
    range = 0.0,
    targeting = Direction,
    look = Slash,
    motion = dash(2.0, 0.2),
    max_targets = 3,
    steps = [hit(cone(2.5, 90.0), &[damage(50.0)]).after(0.2)],
)]
pub struct RunicThrust {}

runic_variants!(
    RunicThrust,
    &[hit(
        cone(2.5, 90.0),
        &[
            damage(120.0),
            bonus_damage_if(crate::StatusId::Burning, 40.0),
        ]
    )
    .after(0.2)],
    &[hit(
        cone(2.5, 90.0),
        &[
            damage(72.0),
            inflict(Staggered),
            to_caster(Warded.shielding(25.0).lasting(2.0)),
        ]
    )
    .after(0.2)],
    &[hit(cone(2.5, 90.0), &[damage(54.0), heal(48.0)]).after(0.2)],
    &[hit(
        cone(2.5, 90.0),
        &[damage(60.0), inflict(ArcaneMark), restore_mana(6.0)]
    )
    .after(0.2)]
);
