use bevy::{platform::collections::HashSet, prelude::*};
use bevy_replicon::prelude::FromClient;

use super::{Executing, Order, Player};
use crate::{
    actors::{Mover, Position},
    combat::{
        cast::{Casting, Channeling, CombatEvent},
        control::Freedom,
        damage::{Dead, Died},
        fight::InCombat,
        knocked_out::KnockedOut,
        pvp_fight::PvpFight,
        recap::DamageRecap,
        shove::Shove,
        status::Statuses,
    },
    config::FINISH_TIME,
    mounts::{Calling, Riding},
};

/// Tiles that a crowd can push one aside without stopping them.
const NUDGE: f32 = 0.3;

type Executors<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Player,
        &'static mut Executing,
        &'static Position,
        &'static Mover,
        &'static Order,
        &'static Statuses,
        Option<&'static Shove>,
        (
            Has<Casting>,
            Has<Channeling>,
            Has<Riding>,
            Has<Calling>,
            Has<Dead>,
        ),
    ),
>;

/// Finishes who is on the ground, unless any damage, a step or a control makes
/// it start over.
pub(crate) fn execute(
    mut commands: Commands,
    time: Res<Time>,
    mut events: MessageReader<CombatEvent>,
    mut executors: Executors,
    mut victims: Query<Option<&mut DamageRecap>, With<KnockedOut>>,
    mut deaths: MessageWriter<Died>,
    mut history: MessageWriter<crate::combat::history::Defeat>,
    people: Query<(&Player, &crate::items::inventory::Inventory)>,
    mut requests: MessageReader<FromClient<super::PlayerCommand>>,
    down: Query<(Entity, &crate::net::Controller), (With<Dead>, With<KnockedOut>)>,
) {
    // A blow stopped by a shield counts too.
    let hurt: HashSet<Entity> = events
        .read()
        .filter_map(|event| match event {
            CombatEvent::Damaged { target, .. } | CombatEvent::Absorbed { target, .. } => {
                Some(*target)
            }
            _ => None,
        })
        .collect();
    let mut finished = HashSet::new();
    for (
        entity,
        player,
        mut executing,
        position,
        mover,
        order,
        statuses,
        shove,
        (is_casting, is_channeling, is_riding, is_calling, is_dead),
    ) in &mut executors
    {
        let target = executing.target;
        let is_interrupted = hurt.contains(&entity)
            || is_dead
            || is_casting
            || is_channeling
            || is_riding
            || is_calling
            || shove.is_some()
            || *order != Order::None
            || mover.is_moving()
            || position.0.distance(executing.from) > NUDGE
            || !Freedom::of(statuses, shove).cast
            || finished.contains(&target);
        let Ok(recap) = victims.get_mut(target) else {
            commands.entity(entity).remove::<Executing>();
            continue;
        };
        if is_interrupted {
            commands.entity(entity).remove::<Executing>();
            continue;
        }
        let elapsed = &mut executing.bypass_change_detection().elapsed;
        *elapsed += time.delta_secs();
        if *elapsed < FINISH_TIME {
            continue;
        }
        finished.insert(target);
        if let Some(mut recap) = recap {
            recap.finisher = Some(player.name.clone());
        }
        commands.entity(target).remove::<KnockedOut>();
        commands.entity(entity).remove::<Executing>();
        commands
            .entity(entity)
            .insert((InCombat::default(), PvpFight::default()));
        deaths.write(Died(target));
        crate::combat::history::record(&mut history, &people, target, Some(entity));
    }
    // A finisher who completed this tick has priority. Each victim dies only once.
    for request in requests.read() {
        if matches!(request.message, super::PlayerCommand::GiveUp)
            && let Some((target, _)) = down
                .iter()
                .find(|(_, controller)| controller.0 == Some(request.client_id))
            && finished.insert(target)
        {
            commands.entity(target).remove::<KnockedOut>();
            deaths.write(Died(target));
            crate::combat::history::record(&mut history, &people, target, None);
        }
    }
}
