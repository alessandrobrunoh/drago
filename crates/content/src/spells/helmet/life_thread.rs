use bevy::prelude::Entity;
use drago_macros::spell;

use crate::definition::{Action, Cast, Side};

/// Tiles at which the thread finds someone, the same as the circle.
const REACH: f32 = 8.0;

/// The most wounded gets 130 in all: the thread and then the circle.
#[spell(
    key = "life_thread",
    name = "Filo di vita",
    cooldown = 24.0,
    cast_time = INSTANT,
    mana = 30.0,
    targeting = Caster,
    look = Light,
    steps = [hit(circle(8.0), &[heal(10.0)])],
    note = "L'alleato più ferito, o tu, recupera altri 120 punti vita",
)]
pub struct LifeThread {}

impl Action for LifeThread {
    /// Before the circle, which could change who is the most wounded.
    fn on_release(&self, cast: &mut dyn Cast) {
        if let Some(ally) = most_wounded(cast) {
            cast.heal(ally, 120.0);
        }
    }
}

fn most_wounded(cast: &dyn Cast) -> Option<Entity> {
    let center = cast.position(cast.caster())?;
    cast.around(center, REACH, Side::Allied)
        .into_iter()
        .filter_map(|ally| Some((ally, cast.health(ally)?)))
        .min_by(|(_, a), (_, b)| a.total_cmp(b))
        .map(|(ally, _)| ally)
}
