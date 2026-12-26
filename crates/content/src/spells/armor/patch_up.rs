use drago_macros::spell;

use crate::definition::{Action, Cast};

#[spell(
    key = "patch_up",
    name = "Toppa",
    cooldown = 24.0,
    cast_time = INSTANT,
    mana = 25.0,
    targeting = Caster,
    look = Leaf,
    steps = [hit(Shape::Unit, &[heal(45.0)])],
    note = "Più sei ferito più cura, fino a 165 in tutto",
)]
pub struct PatchUp {}

impl Action for PatchUp {
    /// Before the step, which already closes part of the wound.
    fn on_release(&self, cast: &mut dyn Cast) {
        let caster = cast.caster();
        if let Some(health) = cast.health(caster) {
            cast.heal(caster, 120.0 * (1.0 - health));
        }
    }
}
