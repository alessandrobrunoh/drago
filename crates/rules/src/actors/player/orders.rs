//! What a player does on its own until told otherwise: walk, chase, attack.

use bevy::{platform::collections::HashSet, prelude::*};

use super::{Executing, Order, Player};
use crate::{
    actors::{Allegiance, Body, Facing, Mover, Position, side_of},
    battle::Team,
    combat::{
        attack::{Arms, AutoAttack},
        cast::{Aim, CastRequest, Casting, Channeling, Cooldowns, is_walled},
        damage::Dead,
        definition::Side,
        fight::InCombat,
        knocked_out::KnockedOut,
        pvp_fight::PvpFight,
    },
    config::REACH,
    dungeons::{Fixture, Using},
    gathering::{Deposit, Gathering, is_enough, pieces_left},
    guilds::GuildTag,
    items::{
        chest::{AtChest, Chest},
        crafting::AtCrafter,
        inventory::Inventory,
        sack::{AtSack, Sack, SackContent},
        vault::AtVault,
    },
    mounts::{Riding, Wounds, get_off},
    siege::Side as SiegeSide,
    social::{Party, tell},
    world::grid::{Map, tile_center},
};

/// Orders to walk closer than this are ignored, or the character would tremble.
pub const HERE: f32 = 0.3;

type Ordered<'w, 's> = Query<
    'w,
    's,
    (
        Allegiance,
        (&'static Position, &'static mut Facing),
        &'static Arms,
        &'static mut AutoAttack,
        &'static mut Mover,
        &'static mut Order,
        &'static Inventory,
        &'static Cooldowns,
        Has<Casting>,
        Has<Channeling>,
        (Option<&'static Riding>, &'static mut Wounds),
        Option<&'static Gathering>,
    ),
    (With<Player>, Without<Dead>),
>;

pub(crate) fn follow_orders(
    mut commands: Commands,
    map: Res<Map>,
    chest: Res<Chest>,
    mut players: Ordered,
    characters: Query<(Allegiance, &Position, &Body), Without<Dead>>,
    sacks: Query<(&Position, &Sack, &SackContent)>,
    fixtures: Query<(&Position, &Fixture)>,
    deposits: Query<&Deposit>,
    down: Query<&Position, With<KnockedOut>>,
    people: Query<(
        Option<&Party>,
        Has<Team>,
        Option<&SiegeSide>,
        Option<&GuildTag>,
    )>,
    finishers: Query<&Executing>,
    mut requests: MessageWriter<CastRequest>,
) {
    // Only one at a time finishes the same player.
    let mut taken: HashSet<Entity> = finishers.iter().map(|it| it.target).collect();
    // A companion, or somebody of a battle, is nobody to finish.
    let may_finish = |own: Entity, victim: Entity| {
        let party_of = |who| people.get(who).ok().and_then(|(party, ..)| party.copied());
        let side_of = |who| {
            let side = people.get(who).ok().and_then(|(_, _, side, _)| side);
            side.map(|side| side.id)
        };
        let guild_of = |who| {
            let guild = people.get(who).ok().and_then(|(.., guild)| guild);
            guild.map(|guild| guild.id)
        };
        let is_in_battle = people.get(own).is_ok_and(|(_, in_battle, ..)| in_battle);
        let is_siege = side_of(own).is_some() && side_of(victim).is_some();
        !is_in_battle
            && party_of(own).is_none_or(|party| party_of(victim) != Some(party))
            && side_of(own).is_none_or(|side| side_of(victim) != Some(side))
            && (is_siege || guild_of(own).is_none_or(|guild| guild_of(victim) != Some(guild)))
    };
    for (
        own,
        (position, mut facing),
        arms,
        mut auto,
        mut mover,
        mut order,
        inventory,
        cooldowns,
        casting,
        channeling,
        (riding, mut wounds),
        gathering,
    ) in &mut players
    {
        let entity = own.0;
        let is_riding = riding.is_some();
        // What a runic spell does depends on the rune of the weapon.
        let rune = inventory.weapon_rune(is_riding);
        auto.target = match *order {
            Order::Attack(unit) if arms.0.is_some() => Some(unit),
            _ => None,
        };
        if casting || channeling {
            continue;
        }
        let errand = match *order {
            // What is done on the plot is walked to by the siege.
            Order::None | Order::Strike(_) | Order::PassGate(_) | Order::Claim => continue,
            Order::Cast { spell, unit, .. } => characters
                .get(unit)
                .ok()
                .filter(|_| cooldowns.is_ready(spell) && inventory.knows(spell, is_riding))
                .map(|(_, target, body)| (target.0, spell.runic_def(rune).range + body.0)),
            Order::Attack(unit) => characters
                .get(unit)
                .ok()
                .filter(|(other, ..)| side_of(own.into(), (*other).into()) == Side::Hostile)
                // Without a way to strike, as on a horse, the enemy is just followed.
                .map(|(_, target, body)| (target.0, arms.0.map_or(REACH, |a| a.range) + body.0)),
            Order::OpenChest => Some((map.arena.chest, REACH)),
            Order::Use(fixture) => fixtures
                .get(fixture)
                .ok()
                .map(|(target, _)| (target.0, REACH)),
            Order::OpenVault => map
                .city
                .and_then(|city| city.nearest_vault(position.0))
                .map(|place| (place, REACH)),
            Order::OpenSack(sack) => sacks.get(sack).ok().map(|(target, ..)| (target.0, REACH)),
            Order::Talk(npc) => map
                .city
                .and_then(|city| city.place_of(npc))
                .map(|place| (place, REACH)),
            Order::Gather(at) => map
                .vein(at)
                .filter(|vein| is_enough(*vein, inventory.tool()))
                .filter(|_| pieces_left(at, deposits) > 0)
                .map(|_| (tile_center(at), REACH)),
            Order::Finish(victim) => down
                .get(victim)
                .ok()
                // Nobody is hurt from the city, or inside it.
                .filter(|target| !map.is_safe(position.0) && !map.is_safe(target.0))
                .filter(|_| may_finish(entity, victim))
                .map(|target| (target.0, REACH)),
        };
        // The target died, or was taken, or the spell was used in the meantime.
        let Some((target, reach)) = errand else {
            mover.stop();
            auto.target = None;
            *order = match *order {
                Order::Cast {
                    then: Some(unit), ..
                } => Order::Attack(unit),
                _ => Order::None,
            };
            continue;
        };

        // Hands do not go up or down a cliff either.
        let is_out_of_reach = position.0.distance(target) > reach
            || match *order {
                Order::Cast { spell, .. } => {
                    is_walled(&map, spell.runic_def(rune), position.0, target)
                }
                Order::Attack(_) if arms.0.is_some_and(|attack| !attack.is_close()) => false,
                _ => map.has_barrier(position.0, target),
            };
        if is_out_of_reach {
            let is_going = mover
                .destination()
                .is_some_and(|end| end.distance(target) < reach.min(1.6));
            if !is_going {
                mover.head_to(&map, position.0, target);
                if !mover.is_moving() {
                    *order = Order::None;
                    auto.target = None;
                }
            }
            continue;
        }

        mover.stop();
        let next = match *order {
            Order::Attack(unit) => Order::Attack(unit),
            Order::Cast { spell, unit, then } => {
                requests.write(CastRequest {
                    caster: entity,
                    spell,
                    aim: Aim {
                        point: target,
                        second_point: None,
                        unit: Some(unit),
                    },
                });
                then.map_or(Order::None, Order::Attack)
            }
            Order::OpenChest => {
                if chest.is_unlocked {
                    commands
                        .entity(entity)
                        .insert(AtChest(target))
                        .remove::<AtSack>();
                }
                Order::None
            }
            Order::Use(what) => {
                // Nobody rides into a dungeon.
                if let Some(riding) = riding {
                    let place = (*position, *facing);
                    get_off(&mut commands, entity, riding, &mut wounds, place);
                }
                if let Ok((_, fixture)) = fixtures.get(what) {
                    facing.0 = (target - position.0).normalize_or(facing.0);
                    commands
                        .entity(entity)
                        .insert(Using::new(what, *fixture, target));
                }
                Order::None
            }
            // One window at a time.
            Order::OpenSack(what) => {
                if let Ok((_, sack, content)) = sacks.get(what) {
                    commands
                        .entity(entity)
                        .insert(AtSack::new(what, sack, content))
                        .remove::<(AtChest, AtCrafter, AtVault)>();
                }
                Order::None
            }
            Order::OpenVault => {
                commands
                    .entity(entity)
                    .insert(AtVault)
                    .remove::<(AtCrafter, AtSack)>();
                Order::None
            }
            Order::Talk(npc) => {
                commands
                    .entity(entity)
                    .insert(AtCrafter(npc))
                    .remove::<(AtSack, AtVault)>();
                Order::None
            }
            Order::Gather(at) => {
                if let Some(riding) = riding {
                    let place = (*position, *facing);
                    get_off(&mut commands, entity, riding, &mut wounds, place);
                }
                // Asking again for the same tree does not start the piece again.
                let is_new = gathering.is_none_or(|gathering| gathering.at != at);
                if let Some(vein) = map.vein(at).filter(|_| is_new) {
                    facing.0 = (target - position.0).normalize_or(facing.0);
                    commands
                        .entity(entity)
                        .insert(Gathering::new(at, vein, inventory.tool()));
                }
                Order::None
            }
            Order::Finish(victim) => {
                if let Some(riding) = riding {
                    let place = (*position, *facing);
                    get_off(&mut commands, entity, riding, &mut wounds, place);
                }
                if taken.insert(victim) {
                    facing.0 = (target - position.0).normalize_or(facing.0);
                    // Finishing somebody is fighting against a player.
                    commands.entity(entity).insert((
                        Executing {
                            target: victim,
                            elapsed: 0.0,
                            from: position.0,
                        },
                        InCombat::default(),
                        PvpFight::default(),
                    ));
                } else {
                    commands.queue(move |world: &mut World| {
                        tell(world, entity, "Qualcun altro lo sta già finendo");
                    });
                }
                Order::None
            }
            // Skipped above.
            Order::None | Order::Strike(_) | Order::PassGate(_) | Order::Claim => continue,
        };
        order.set_if_neq(next);
    }
}
