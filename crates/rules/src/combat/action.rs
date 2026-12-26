//! Runs the `impl Action` of the spells that have one.

use bevy::prelude::*;

use super::{
    definition::{Cast, EffectKind, Side},
    effects::{Field, Strike},
    spells::{SpellId, StatusId},
};
use crate::actors::Stance;

/// The hand that an [`Action`](super::definition::Action) moves.
struct Hand<'a, 'w, 's> {
    field: &'a mut Field<'w, 's>,
    strike: &'a Strike,
    own: Stance,
}

impl Cast for Hand<'_, '_, '_> {
    fn caster(&self) -> Entity {
        self.strike.author
    }

    fn side(&self, who: Entity) -> Option<Side> {
        self.field.side(self.own, who)
    }

    fn position(&self, who: Entity) -> Option<Vec2> {
        self.field.position(who)
    }

    fn health(&self, who: Entity) -> Option<f32> {
        self.field.health(who)
    }

    fn stacks(&self, who: Entity, status: StatusId) -> u8 {
        self.field
            .statuses(who)
            .map_or(0, |statuses| statuses.level_of(status.def()))
    }

    fn around(&self, center: Vec2, radius: f32, side: Side) -> Vec<Entity> {
        self.field.around(self.own, center, radius, side)
    }

    fn apply(&mut self, who: Entity, effect: EffectKind) {
        self.field.affect(self.strike, who, effect);
    }
}

/// The spell leaves its caster.
pub(super) fn release(field: &mut Field, strike: &Strike, spell: SpellId) {
    run(field, strike, spell, |action, hand| action.on_release(hand));
}

/// A step of the spell reached these characters.
pub(super) fn hit(field: &mut Field, strike: &Strike, spell: SpellId, reached: &[Entity]) {
    run(field, strike, spell, |action, hand| {
        for target in reached {
            action.on_hit(hand, *target);
        }
    });
}

fn run(
    field: &mut Field,
    strike: &Strike,
    spell: SpellId,
    act: impl FnOnce(&dyn super::definition::Action, &mut dyn Cast),
) {
    let (Some(action), Some(own)) = (spell.action(), field.stance(strike.author)) else {
        return;
    };
    act(action, &mut Hand { field, strike, own });
}
