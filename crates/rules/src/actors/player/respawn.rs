//! What a death costs, and the return after it.

use bevy::prelude::*;

use super::{Order, Player, Queue, Respawning};
use crate::{
    actors::{Mover, Position},
    battle::Team,
    combat::{
        attack::AutoAttack,
        cast::{Casting, Channeling, Cooldowns, Standing},
        crowd::Assailants,
        damage::{Dead, Health},
        fight::{Fight, InCombat},
        mana::Mana,
        shove::Shove,
        status::Statuses,
    },
    config::{BATTLE_RESPAWN, PLAYER_RESPAWN},
    dungeons::Inside,
    items::{chest::AtChest, inventory::Inventory, sack::Fallen},
    mounts,
    world::grid::Map,
};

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
        Option<&'static Team>,
        Option<&'static mut Respawning>,
    ),
    With<Dead>,
>;

pub(crate) fn respawn(
    mut commands: Commands,
    time: Res<Time>,
    map: Res<Map>,
    mut fallen: MessageWriter<Fallen>,
    mut players: DeadPlayers,
) {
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
        team,
        waiting,
    ) in &mut players
    {
        let Some(mut waiting) = waiting else {
            mover.stop();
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
                .insert((
                    Respawning(wait),
                    AutoAttack::default(),
                    Assailants::default(),
                ));
            mounts::forget(&mut player);
            continue;
        };
        // The passing of time is not worth telling the clients.
        let left = &mut waiting.bypass_change_detection().0;
        *left -= time.delta_secs();
        if *left <= 0.0 {
            position.0 = team.map_or(map.start, |team| team.base());
            inventory.arm();
            health.current = health.max;
            mana.current = mana.max;
            statuses.clear();
            cooldowns.clear();
            // Who dies in a dungeon comes back out of it.
            commands
                .entity(entity)
                .remove::<(Dead, Respawning, Inside)>();
        }
    }
}
