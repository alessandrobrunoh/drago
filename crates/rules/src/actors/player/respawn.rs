//! The return after a death.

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
    mounts,
    world::grid::Map,
};

type Fallen<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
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
    (With<Player>, With<Dead>),
>;

pub(crate) fn respawn(mut commands: Commands, time: Res<Time>, map: Res<Map>, mut players: Fallen) {
    for (
        entity,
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
            let wait = team.map_or(PLAYER_RESPAWN, |_| BATTLE_RESPAWN);
            let mut player = commands.entity(entity);
            player
                .remove::<(Casting, Channeling, Standing, Shove, InCombat)>()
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
