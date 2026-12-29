//! What characters do on the plot: strike, pass a gate, claim the core. And
//! how the siege moves on.

use bevy::{platform::collections::HashSet, prelude::*};

use super::{Banner, Claiming, Side as SiegeSide, Striking, TerritoryChanges};
use crate::{
    actors::{Facing, Mover, Player, Position, player::Order},
    battle::{Queued, Team},
    combat::{
        cast::{CastRequest, Casting, Channeling},
        control::Freedom,
        damage::{Dead, Health},
        definition::Side,
        fight::Blow,
        shove::Shove,
        stats::{Sheet, Stat},
        status::Statuses,
    },
    config::REACH,
    dungeons::Inside,
    items::{
        catalog::{ItemId, Source},
        inventory::Inventory,
    },
    mounts::{Calling, Riding, Wounds, get_off},
    social::tell,
    world::{
        grid::{Map, tile_center, tile_of},
        territory::{BLOW_EVERY, BREACH_REACH, CLAIM_TIME, Plot, Refusal, StructureRef, Territory},
    },
};

/// Whether the tool in the tool slot is the one that breaks a structure: a
/// mallet for walls and gates, a pickaxe for the core.
pub fn has_tool(inventory: &Inventory, target: StructureRef) -> Result<(), Refusal> {
    let (source, refusal) = match target {
        StructureRef::Piece(_) => (Source::Stone, Refusal::NoMallet),
        StructureRef::Core => (Source::Ore, Refusal::NoPickaxe),
    };
    let is_right = inventory
        .tool()
        .is_some_and(|tool| tool.def().gathers == Some(source));
    is_right.then_some(()).ok_or(refusal)
}

fn may_strike(
    territory: &Territory,
    side: Option<SiegeSide>,
    inventory: &Inventory,
    target: StructureRef,
) -> Result<(), Refusal> {
    territory.may_strike(side, target)?;
    has_tool(inventory, target)
}

fn may_claim(
    territory: &Territory,
    side: Option<SiegeSide>,
    inventory: &Inventory,
    has_banner: bool,
) -> Result<(), Refusal> {
    territory.may_claim(side)?;
    let has_banner = has_banner && inventory.count(ItemId::FieldBanner) > 0;
    has_banner.then_some(()).ok_or(Refusal::NoBanner)
}

type Workers<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        (&'static Position, &'static mut Facing),
        &'static mut Mover,
        &'static mut Order,
        Option<&'static SiegeSide>,
        &'static Inventory,
        &'static Statuses,
        Option<&'static Shove>,
        (Has<Casting>, Has<Channeling>),
        Option<&'static Striking>,
        (Has<Banner>, Has<Claiming>),
        Option<&'static Riding>,
        &'static mut Wounds,
    ),
    (With<Player>, Without<Dead>),
>;

/// Walks who was told to do something on the plot, and begins it on arrival.
pub(super) fn follow_orders(
    mut commands: Commands,
    map: Res<Map>,
    territory: Res<Territory>,
    mut workers: Workers,
) {
    for (
        entity,
        (position, mut facing),
        mut mover,
        mut order,
        side,
        inventory,
        statuses,
        shove,
        (casting, channeling),
        striking,
        (has_banner, is_claiming),
        riding,
        mut wounds,
    ) in &mut workers
    {
        let side = side.copied();
        let (target, allowed) = match *order {
            Order::Strike(target) => (target, may_strike(&territory, side, inventory, target)),
            Order::PassGate(slot) => (StructureRef::Piece(slot), territory.may_pass(side, slot)),
            Order::Claim => (
                StructureRef::Core,
                may_claim(&territory, side, inventory, has_banner),
            ),
            _ => continue,
        };
        if casting || channeling {
            continue;
        }
        let Some(plot) = map.plot else {
            *order = Order::None;
            continue;
        };
        if let Err(refusal) = allowed {
            mover.stop();
            *order = Order::None;
            // Who was already at work sees why on its own: it just ended.
            if striking.is_none() {
                commands.queue(move |world: &mut World| {
                    tell(world, entity, refusal.message());
                });
            }
            continue;
        }
        let Some(point) = plot.nearest_point(target, position.0) else {
            *order = Order::None;
            continue;
        };
        if !plot.reaches(&map, position.0, target) {
            let is_going = mover
                .destination()
                .is_some_and(|end| end.distance(point) < REACH.min(1.6));
            if !is_going {
                mover.head_to(&map, position.0, point);
                if !mover.is_moving() {
                    *order = Order::None;
                }
            }
            continue;
        }

        mover.stop();
        facing.0 = (point - position.0).normalize_or(facing.0);
        let mut on_foot = || {
            // Nobody works from the saddle.
            if let Some(riding) = riding {
                let place = (*position, *facing);
                get_off(&mut commands, entity, riding, &mut wounds, place);
            }
        };
        match *order {
            Order::Strike(target) => {
                on_foot();
                if striking.is_none_or(|striking| striking.target != target) {
                    commands.entity(entity).insert(Striking {
                        target,
                        wait: BLOW_EVERY,
                    });
                }
            }
            // Who is held goes through once free.
            Order::PassGate(slot) if Freedom::of(statuses, shove).walk => {
                if let Some(exit) = other_side(&map, plot, slot, position.0) {
                    commands.entity(entity).insert(Position(exit));
                }
                *order = Order::None;
            }
            Order::Claim => {
                on_foot();
                if !is_claiming {
                    commands.entity(entity).insert(Claiming::default());
                }
                *order = Order::None;
            }
            _ => {}
        }
    }
}

/// The free tile across a gate from a position, in the same row if possible.
fn other_side(map: &Map, plot: Plot, slot: u8, from: Vec2) -> Option<Vec2> {
    let rows: Vec<IVec2> = plot.tiles(usize::from(slot)).collect();
    let column = rows.first()?.x;
    let across = if from.x > column as f32 + 0.5 { -1 } else { 1 };
    let row = tile_of(from).y;
    rows.iter()
        .map(|tile| IVec2::new(column + across, tile.y))
        .filter(|at| map.is_walkable(*at))
        .min_by_key(|at| (at.y - row).abs())
        .map(tile_center)
}

/// Blows of mallets and pickaxes. It is a single system, so that a structure
/// falls only once.
pub(super) fn strike(
    mut commands: Commands,
    time: Res<Time>,
    map: Res<Map>,
    mut territory: ResMut<Territory>,
    mut changes: ResMut<TerritoryChanges>,
    mut workers: Query<(
        Entity,
        &Position,
        &mut Striking,
        &mut Order,
        &Mover,
        Option<&SiegeSide>,
        &Inventory,
        (&Sheet, &Statuses),
        Option<&Shove>,
        &Health,
        (Has<Dead>, Has<Casting>, Has<Channeling>),
    )>,
) {
    for (
        entity,
        position,
        mut striking,
        mut order,
        mover,
        side,
        inventory,
        (sheet, statuses),
        shove,
        health,
        (is_dead, casting, channeling),
    ) in &mut workers
    {
        let target = striking.target;
        let is_at_it = !is_dead && *order == Order::Strike(target);
        let allowed = may_strike(&territory, side.copied(), inventory, target);
        let is_near = map
            .plot
            .is_some_and(|plot| plot.reaches(&map, position.0, target));
        if !is_at_it || allowed.is_err() || !is_near {
            commands.entity(entity).remove::<Striking>();
            if is_at_it && allowed.is_err() {
                *order = Order::None;
            }
            continue;
        }
        if casting
            || channeling
            || mover.is_moving()
            || !Freedom::of(statuses, shove).attack
            || health.current <= 0.0
        {
            continue;
        }
        // Faster hands change the time between blows, never their damage.
        let speed = Stat::AttackSpeed.now(sheet, statuses);
        let clock = striking.bypass_change_detection();
        clock.wait -= time.delta_secs() * speed;
        if clock.wait > 0.00001 {
            continue;
        }
        clock.wait += BLOW_EVERY;
        striking.set_changed();
        if territory.damage(target) {
            changes.mark();
            commands.entity(entity).remove::<Striking>();
            *order = Order::None;
        }
    }
}

type Claimants<'w, 's> = Query<
    'w,
    's,
    (
        &'static Player,
        &'static Position,
        &'static mut Claiming,
        &'static mut Inventory,
        Option<&'static SiegeSide>,
        &'static Order,
        &'static Mover,
        &'static Statuses,
        &'static Health,
        (Has<Banner>, Has<Dead>, Has<Shove>),
        (Has<Casting>, Has<Channeling>),
        (Has<Riding>, Has<Calling>),
        (Has<Team>, Has<Queued>, Has<Inside>),
    ),
>;

/// Runs the claims. Whatever interrupts one in this step counts before its end,
/// and nothing is consumed by an interrupted one. The first claim to finish
/// wins: of two that finish in the same step, that of the lowest character.
pub(super) fn claim(
    mut commands: Commands,
    time: Res<Time>,
    map: Res<Map>,
    mut territory: ResMut<Territory>,
    mut changes: ResMut<TerritoryChanges>,
    mut blows: MessageReader<Blow>,
    mut casts: MessageReader<CastRequest>,
    claimants: Query<(Entity, &Player), With<Claiming>>,
    mut claims: Claimants,
) {
    let hurt: HashSet<Entity> = blows
        .read()
        .filter(|blow| blow.side == Side::Hostile && blow.lost > 0.0)
        .map(|blow| blow.target)
        .collect();
    let casters: HashSet<Entity> = casts.read().map(|request| request.caster).collect();
    let mut order_of_arrival: Vec<_> = claimants
        .iter()
        .map(|(entity, player)| (player.id, entity))
        .collect();
    order_of_arrival.sort_unstable();
    for (_, entity) in order_of_arrival {
        let Ok((
            _,
            position,
            mut claiming,
            mut inventory,
            side,
            order,
            mover,
            statuses,
            health,
            (has_banner, is_dead, is_shoved),
            (casting, channeling),
            (is_riding, is_calling),
            (team, queued, inside),
        )) = claims.get_mut(entity)
        else {
            continue;
        };
        let freedom = Freedom::of(statuses, None);
        let is_interrupted = may_claim(&territory, side.copied(), &inventory, has_banner).is_err()
            || !map
                .plot
                .is_some_and(|plot| plot.reaches(&map, position.0, StructureRef::Core))
            || *order != Order::None
            || mover.is_moving()
            || is_dead
            || health.current <= 0.0
            || is_shoved
            || !freedom.walk
            || !freedom.cast
            || statuses.taunted_by().is_some()
            || casting
            || channeling
            || is_riding
            || is_calling
            || team
            || queued
            || inside
            || hurt.contains(&entity)
            || casters.contains(&entity);
        if is_interrupted {
            commands.entity(entity).remove::<Claiming>();
            continue;
        }
        let clock = claiming.bypass_change_detection();
        clock.elapsed += time.delta_secs();
        if clock.elapsed < CLAIM_TIME - 0.0001 {
            continue;
        }
        commands.entity(entity).remove::<(Claiming, Banner)>();
        // The banner and the owner change together, and are saved together.
        if inventory.count(ItemId::FieldBanner) > 0 && territory.conquer() {
            inventory.take(ItemId::FieldBanner, 1);
            changes.mark();
        }
    }
}

/// The breach of the base, and the clock of the siege.
pub(super) fn pass_time(
    time: Res<Time>,
    map: Res<Map>,
    mut territory: ResMut<Territory>,
    mut changes: ResMut<TerritoryChanges>,
    players: Query<(&Position, &SiegeSide), (With<Player>, Without<Dead>)>,
) {
    let (Some(plot), Some(attacker)) = (map.plot, territory.phase.attacker()) else {
        return;
    };
    // A breach in the last step of the round still counts.
    let is_inside = players.iter().any(|(position, side)| {
        side.id == attacker
            && position.0.distance(plot.center) <= BREACH_REACH
            && !map.has_barrier(position.0, plot.center)
    });
    if is_inside && territory.breach() {
        return;
    }
    if territory.pass(time.delta_secs()) {
        changes.mark();
    }
}
