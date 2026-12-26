//! The part of a spell that data cannot say.
//!
//! ```ignore
//! #[spell(key = "light", note = "Cura anche l'alleato ferito più vicino.", ...)]
//! pub struct Light {}
//!
//! impl Action for Light {
//!     fn on_hit(&self, cast: &mut dyn Cast, target: Entity) {
//!         if let Some(ally) = cast.nearest_wounded(target, 5.0) {
//!             cast.heal(ally, 15.0);
//!         }
//!     }
//! }
//! ```
//!
//! It runs only where the rules run, never on the client of a server.

use bevy::prelude::{Entity, Vec2};

use super::{Dose, EffectKind, Side};
use crate::StatusId;

/// Added to a spell that has a `note`. The build connects the two.
pub trait Action: Sync {
    /// Once, when the spell leaves its caster.
    fn on_release(&self, _cast: &mut dyn Cast) {}

    /// For each enemy or ally that a step hits, after the effects of the step.
    fn on_hit(&self, _cast: &mut dyn Cast, _target: Entity) {}
}

/// What an [`Action`] can see and do. Everything it does goes through the same
/// formulas as the other spells.
pub trait Cast {
    fn caster(&self) -> Entity;
    /// Side of a character, seen by the caster. `None` for the dead.
    fn side(&self, who: Entity) -> Option<Side>;
    fn position(&self, who: Entity) -> Option<Vec2>;
    /// Share of health left, from 0 to 1.
    fn health(&self, who: Entity) -> Option<f32>;
    /// How many times a status is on a character. Zero when it is not there.
    fn stacks(&self, who: Entity, status: StatusId) -> u8;
    /// Living characters of a side around a point, the nearest first.
    fn around(&self, center: Vec2, radius: f32, side: Side) -> Vec<Entity>;
    fn apply(&mut self, who: Entity, effect: EffectKind);
}

/// Shorter ways to write the most common things.
impl dyn Cast + '_ {
    pub fn has(&self, who: Entity, status: StatusId) -> bool {
        self.stacks(who, status) > 0
    }

    /// The wounded ally of the caster, itself included, that is the nearest to
    /// another character. `None` when nobody is wounded.
    pub fn nearest_wounded(&self, near: Entity, radius: f32) -> Option<Entity> {
        let center = self.position(near)?;
        self.around(center, radius, Side::Allied)
            .into_iter()
            .find(|ally| self.health(*ally).is_some_and(|health| health < 1.0))
    }

    pub fn damage(&mut self, who: Entity, amount: f32) {
        self.apply(who, EffectKind::Damage(amount));
    }

    pub fn heal(&mut self, who: Entity, amount: f32) {
        self.apply(who, EffectKind::Heal(amount));
    }

    /// Gives a status, to friend or enemy.
    pub fn inflict(&mut self, who: Entity, status: Dose) {
        self.apply(who, EffectKind::Apply(status));
    }
}
