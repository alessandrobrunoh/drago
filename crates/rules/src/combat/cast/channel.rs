//! Spells that last as long as their caster keeps them going.

use bevy::prelude::*;

use super::{ActiveSpell, Channeling, CombatEvent, Standing};
use crate::combat::{control::Freedom, damage::Dead, shove::Shove, status::Statuses};

/// Drop only what belongs to this cast, not an earlier pool or an enemy push.
pub(crate) fn cancel_channel(
    commands: &mut Commands,
    caster: Entity,
    channel: &Channeling,
    shove: Option<&Shove>,
    spells: &Query<(Entity, &ActiveSpell)>,
) {
    commands.entity(caster).remove::<Channeling>();
    if shove.is_some_and(|shove| shove.dash == Some(channel.cast)) {
        commands.entity(caster).remove::<Shove>();
    }
    for (entity, active) in spells {
        if active.caster == caster && active.cast == channel.cast {
            commands.entity(entity).despawn();
        }
    }
}

pub(in crate::combat) fn progress_channels(
    mut commands: Commands,
    time: Res<Time>,
    mut channels: Query<(
        Entity,
        &mut Channeling,
        &Statuses,
        Option<&Shove>,
        Has<Dead>,
    )>,
    mut standing: Query<(Entity, &mut Standing)>,
    spells: Query<(Entity, &ActiveSpell)>,
    mut events: MessageWriter<CombatEvent>,
) {
    for (entity, mut stand) in &mut standing {
        stand.bypass_change_detection().0 -= time.delta_secs();
        if stand.0 <= 0.0 {
            commands.entity(entity).remove::<Standing>();
        }
    }
    for (caster, mut channel, statuses, shove, dead) in &mut channels {
        let spell = channel.spell;
        let def = spell.runic_def(channel.rune);
        let interrupted = def.interruptible && !Freedom::of(statuses, shove).keeps_casting();
        if dead || interrupted {
            cancel_channel(&mut commands, caster, &channel, shove, &spells);
            if !dead {
                events.write(CombatEvent::Interrupted {
                    caster,
                    spell,
                    rune: channel.rune,
                });
            }
            continue;
        }
        channel.bypass_change_detection().elapsed += time.delta_secs();
        if channel.elapsed >= def.channel {
            commands.entity(caster).remove::<Channeling>();
        }
    }
}
