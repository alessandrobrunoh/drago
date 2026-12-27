//! What a death costs, and the return after it.

use bevy::{platform::collections::HashSet, prelude::*};
use bevy_replicon::prelude::*;

use super::{Order, Player, PlayerCommand, Queue, Respawning, still::still};
use crate::{
    actors::{Mover, Position},
    battle::Team,
    combat::{
        cast::Cooldowns,
        damage::{Dead, Health},
        fight::Fight,
        knocked_out::KnockedOut,
        mana::Mana,
        recap::{DamageLedger, DamageRecap},
        status::Statuses,
    },
    config::{BATTLE_RESPAWN, PLAYER_RESPAWN},
    dungeons::Inside,
    items::{chest::AtChest, inventory::Inventory, sack::Fallen},
    mounts,
    net::Controller,
    world::grid::Map,
};

/// Who is only knocked out loses nothing and does not come back from here.
type DeadPlayers<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        (&'static Player, &'static mut Inventory),
        &'static mut Position,
        (&'static mut Health, &'static mut Mana),
        &'static mut Statuses,
        &'static mut Cooldowns,
        &'static mut Mover,
        &'static mut Order,
        &'static mut Queue,
        &'static mut Fight,
        Option<&'static mut DamageLedger>,
        Option<&'static Team>,
        Option<&'static mut Respawning>,
    ),
    With<Dead>,
>;

/// A death empties the player at once. They come back only when they ask, after a
/// short wait.
pub(crate) fn respawn(
    mut commands: Commands,
    time: Res<Time>,
    map: Res<Map>,
    mut fallen: MessageWriter<Fallen>,
    mut players: DeadPlayers,
) {
    let asking: HashSet<ClientId> = inbox
        .read()
        .filter(|command| matches!(command.message, PlayerCommand::Respawn))
        .map(|command| command.client_id)
        .collect();
    for (
        entity,
        (player, mut inventory),
        mut position,
        (mut health, mut mana),
        mut statuses,
        mut cooldowns,
        mut mover,
        mut order,
        mut queue,
        mut fight,
        ledger,
        team,
        waiting,
    ) in &mut players
    {
        let Some(mut waiting) = waiting else {
            mover.stop();
            statuses.clear();
            *order = Order::None;
            *queue = Queue::default();
            *fight = Fight::default();
            // Everything goes from the player to the ground in this same step. A
            // battle is only a game: there nothing is lost.
            if team.is_none() {
                fallen.write(Fallen {
                    name: player.name.clone(),
                    position: position.0,
                    gold: 0,
                    items: inventory.lose_all(),
                });
            }
            let wait = team.map_or(PLAYER_RESPAWN, |_| BATTLE_RESPAWN);
            let mut player = commands.entity(entity);
            player
                // The chest too: what the dead took from it would be safe.
                .remove::<(Casting, Channeling, Standing, Shove, InCombat, AtChest)>()
            player.insert(Respawning(wait));
            mounts::forget(&mut player);
            continue;
        };
        // The passing of time is not worth telling the clients.
        let left = &mut waiting.bypass_change_detection().0;
        *left -= time.delta_secs();
        let is_asking = controller.0.is_some_and(|client| asking.contains(&client));
            inventory.arm();
            health.current = health.max;
            mana.current = mana.max;
            statuses.clear();
            cooldowns.clear();
            // Who dies in a dungeon comes back out of it.
            continue;
        }
        position.0 = team.map_or(map.start, |team| team.base());
        inventory.arm();
        health.current = health.max;
        mana.current = mana.max;
        statuses.clear();
        cooldowns.clear();
        if let Some(mut ledger) = ledger {
            *ledger = DamageLedger::default();
        }
        // Who dies in a dungeon comes back out of it.
        commands
            .entity(entity)
            .remove::<(Dead, Respawning, Inside, DamageRecap)>();
    }
}
