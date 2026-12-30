//! Checks and obeys what a player asks.

use bevy::{
    platform::collections::{HashMap, HashSet},
    prelude::*,
};
use bevy_replicon::prelude::*;

use super::{
    Executing, Order, Player, PlayerCommand, Queue, on_map, orders::HERE, queue::COMMITTED,
    services,
};
use crate::{
    actors::{Mover, Position},
    battle::Queued,
    combat::{
        cast::{ActiveSpell, Aim, Casting, Channeling, Cooldowns, cancel_channel},
        damage::Dead,
        definition::{Dose, Walk},
        fight::InCombat,
        knocked_out::KnockedOut,
        mana::Mana,
        shove::Shove,
        status::{Giver, Statuses},
    },
    config::{CAST_BUFFER, WALK_AWAY},
    dungeons::{Arriving, Using, doors::explore},
    gathering::Gathering,
    gold::{Gold, GoldReason, Ledger},
    items::{
        catalog::Slot,
        chest::{AtChest, Chest, DungeonChest},
        crafting::{AtCrafter, craft_drawn},
        inventory::{Inventory, MoveRefusal, Place, Signature, TOO_HEAVY},
        rarity::Rarity,
        sack::{AtSack, SackContent, Taking},
        tabs::Desk,
        vault::AtVault,
    },
    mounts::{Calling, Riding},
    net::Controller,
    siege::Claiming,
    social::tell,
    world::{grid::Map, random::Rng},
};

/// Commands accepted from each person in a single step. A person cannot give
/// this many: the rest comes from someone trying to slow the server down.
const MOST_COMMANDS: usize = 16;

type Commanded<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        (&'static Controller, &'static Player),
        &'static Position,
        &'static mut Mover,
        &'static mut Order,
        &'static mut Queue,
        (&'static mut Inventory, &'static mut Gold),
        &'static Cooldowns,
        (&'static Mana, &'static mut Statuses),
        (
            Option<&'static Casting>,
            Option<&'static Channeling>,
            Option<&'static Shove>,
        ),
        (
            Option<&'static AtChest>,
            Has<AtVault>,
            Option<&'static AtCrafter>,
            Option<&'static AtSack>,
        ),
        (
            Has<Dead>,
            Has<KnockedOut>,
            Option<&'static Arriving>,
            Option<&'static Executing>,
            Has<Claiming>,
        ),
        Has<InCombat>,
        Has<Riding>,
        Has<Calling>,
    ),
    // Who waits for a battle does nothing else.
    Without<Queued>,
>;

pub(crate) fn handle_commands(
    mut commands: Commands,
    mut inbox: MessageReader<FromClient<PlayerCommand>>,
    map: Res<Map>,
    mut players: Commanded,
    spells: Query<(Entity, &ActiveSpell)>,
    mut chest: ResMut<Chest>,
    mut dungeon_chests: Query<(&Position, &mut DungeonChest)>,
    mut sacks: Query<(&Position, &mut SackContent)>,
    mut ledger: ResMut<Ledger>,
    mut rng: ResMut<Rng>,
    mut desk: Desk,
) {
    if inbox.is_empty() {
        return;
    }
    let owners: HashMap<ClientId, Entity> = players
        .iter()
        .filter_map(|(entity, (controller, _), ..)| Some((controller.0?, entity)))
        .collect();
    let mut counts: HashMap<ClientId, usize> = HashMap::default();
    let accepted: Vec<_> = inbox
        .read()
        .filter(|command| {
            let count = counts.entry(command.client_id).or_default();
            *count += 1;
            *count <= MOST_COMMANDS
        })
        .collect();
    // Only the last destination counts: looking for a path is the slowest part.
    let mut walking = HashSet::new();
    let last_walk: Vec<bool> = accepted
        .iter()
        .rev()
        .map(|command| {
            let is_walk = matches!(
                command.message,
                PlayerCommand::MoveTo(_) | PlayerCommand::KeepMoving(_)
            );
            is_walk && walking.insert(command.client_id)
        })
        .collect();

    // Casts cancelled in this step: their component is still there.
    let mut cancelled = HashSet::new();
    for (command, is_last_walk) in accepted.iter().zip(last_walk.into_iter().rev()) {
        let Some(&owner) = owners.get(&command.client_id) else {
            continue;
        };
        let Ok((
            entity,
            (_, player),
            position,
            mut mover,
            mut order,
            mut queue,
            (mut inventory, mut gold),
            cooldowns,
            (mana, mut statuses),
            (casting, channel, shove),
            (at_chest, is_at_vault, at_crafter, at_sack),
            (is_dead, is_down, arriving, executing, is_claiming),
            is_fighting,
            is_riding,
            is_calling,
        )) = players.get_mut(owner)
        else {
            continue;
        };
        // Behind the loading screen nobody sees where they click.
        if arriving.is_some_and(Arriving::is_loading) {
            continue;
        }
        if let Some(executing) = executing
            && command.message.stops_finishing()
            // One more click on who is being finished must not start over.
            && !matches!(command.message, PlayerCommand::Finish(it) if it == executing.target)
        {
            commands.entity(entity).remove::<Executing>();
        }
        // Doing anything else gives up a claim. Asking again does not.
        if is_claiming
            && command.message.stops_finishing()
            && !matches!(command.message, PlayerCommand::Claim)
        {
            commands.entity(entity).remove::<Claiming>();
        }
        let casting = casting.filter(|_| !cancelled.contains(&entity));
        let channel = channel.filter(|_| !cancelled.contains(&entity));
        let still = casting
            .is_some_and(|cast| cast.spell.runic_def(cast.rune).walk() == Walk::Still)
            || channel.is_some_and(|cast| cast.spell.runic_def(cast.rune).walk() == Walk::Still);
        match command.message {
            // On the ground one can do nothing at all.
            _ if is_down => {}
            // In the ice one takes no orders, but may still close what is open.
            _ if statuses.is_untouchable()
                && !matches!(
                    command.message,
                    PlayerCommand::CloseChest
                        | PlayerCommand::CloseVault
                        | PlayerCommand::CloseCrafter
                        | PlayerCommand::CloseSack
                ) => {}
            PlayerCommand::Finish(victim) => {
                let is_same = executing.is_some_and(|it| it.target == victim);
                if !is_dead && victim != entity && !is_same {
                    queue.walk = None;
                    queue.cast = None;
                    if still {
                        cancel(&mut commands, entity, channel, shove, &spells);
                        cancelled.insert(entity);
                    }
                    order.set_if_neq(Order::Finish(victim));
                }
            }
            // Changing weapon would be another way to change spells.
            message if is_fighting && message.changes_equipment() => {}
            // Nobody reaches into the vault from far away.
            PlayerCommand::MoveItem { from, to }
                if !is_at_vault && [from, to].iter().any(|place| place.needs_vault()) => {}
            PlayerCommand::MoveItem { from, to } => {
                if [from, to].iter().any(|place| place.is_in_tab()) {
                    let moved = desk.swap(entity, player, &mut inventory, from, to);
                    tell_moved(&mut commands, entity, moved);
                    continue;
                }
                let uses_chest = [from, to].iter().any(|place| place.is_in_chest());
                if !uses_chest {
                    // A move that is refused leaves the bag unchanged.
                    let done = inventory.bypass_change_detection().try_swap(from, to, None);
                    if done.is_ok() {
                        inventory.set_changed();
                    }
                    tell_moved(&mut commands, entity, done.map(|done| done.is_cut));
                    continue;
                }
                let Some(at) = at_chest else {
                    continue;
                };
                // A chest that did not change is not sent again.
                let mut other = dungeon_chests
                    .iter_mut()
                    .find(|(place, _)| place.0 == at.0)
                    .map(|(_, chest)| chest);
                let seen = other.as_deref().map_or(&*chest, |chest| &chest.0);
                if !inventory.can_swap(from, to, Some(seen)) {
                    continue;
                }
                let chest = match &mut other {
                    Some(chest) => &mut chest.0,
                    None => &mut *chest,
                };
                inventory.swap(from, to, Some(chest));
            }
            PlayerCommand::ChooseSpell { place, spell } => inventory.choose_spell(place, spell),
            message if !is_dead && services::is_for_service(message, at_crafter) => {
                let customer = services::Customer {
                    at_crafter,
                    position: position.0,
                    is_fighting,
                    is_riding,
                };
                let answer = services::serve(
                    message,
                    &customer,
                    &map,
                    &mut inventory,
                    &mut gold,
                    &mut ledger,
                );
                if let Err(refusal) = answer {
                    commands.queue(move |world: &mut World| {
                        tell(world, entity, refusal.message());
                    });
                }
            }
            message @ (PlayerCommand::SocketRune { .. } | PlayerCommand::ReplaceRune { .. }) => {
                super::runic::handle_command(&mut inventory, message, at_crafter);
            }
            PlayerCommand::CloseChest => {
                commands.entity(entity).remove::<AtChest>();
            }
            PlayerCommand::DepositMaterials => {
                if is_at_vault {
                    desk.deposit_materials(&mut commands, entity, player, &mut inventory);
                }
            }
            // A bag already in order is neither sent nor saved.
            PlayerCommand::TidyBag => {
                let mut after = Inventory::clone(&inventory);
                after.tidy();
                inventory.set_if_neq(after);
            }
            PlayerCommand::SplitStack {
                place,
                item,
                amount,
                across,
            } => {
                // Only a pile of the bag that stays in it needs no vault.
                if is_at_vault || (!across && matches!(place, Place::Bag(_))) {
                    let pile = (place, item, amount);
                    desk.split(&mut commands, entity, player, &mut inventory, pile, across);
                }
            }
            PlayerCommand::OpenTab(tab) => {
                if is_at_vault {
                    desk.open(entity, player.id, tab);
                }
            }
            PlayerCommand::MoveToTab { from, to } => {
                if is_at_vault {
                    desk.move_to(&mut commands, entity, player, &mut inventory, from, to);
                }
            }
            PlayerCommand::CloseVault => {
                commands.entity(entity).remove::<AtVault>();
            }
            PlayerCommand::CloseCrafter => {
                commands.entity(entity).remove::<AtCrafter>();
            }
            PlayerCommand::CloseSack => {
                commands.entity(entity).remove::<AtSack>();
            }
            // A bag that did not change is neither sent nor saved.
            PlayerCommand::Discard { place, item } => {
                if inventory.bypass_change_detection().discard(place, item) {
                    inventory.set_changed();
                }
            }
            // The rest is not for the dead.
            _ if is_dead => {}
            // The piece and the status change in the same step, and are saved
            // together.
            PlayerCommand::Consume { item, .. }
                if is_fighting && item.def().slot == Some(Slot::Food) =>
            {
                commands.queue(move |world: &mut World| {
                    tell(world, entity, "Non puoi mangiare in combattimento");
                });
            }
            PlayerCommand::Consume { place, item } => {
                if let Some(status) = inventory.bypass_change_detection().use_one(place, item) {
                    inventory.set_changed();
                    let giver = Giver {
                        author: entity,
                        cast: 0,
                        damage: 1.0,
                        healing: 1.0,
                    };
                    statuses.apply(Dose::new(status.def()), giver);
                }
            }
            PlayerCommand::MoveTo(target) => {
                let Some(target) = on_map(target) else {
                    continue;
                };
                order.set_if_neq(Order::None);
                queue.cast = None;
                if still && casting.is_some_and(|casting| casting.remaining() <= COMMITTED) {
                    queue.walk = Some(target);
                    continue;
                }
                if still {
                    cancel(&mut commands, entity, channel, shove, &spells);
                    cancelled.insert(entity);
                }
                queue.walk = None;
                if is_last_walk {
                    mover.head_to(&map, position.0, target);
                }
            }
            PlayerCommand::KeepMoving(target) => {
                let Some(target) = on_map(target) else {
                    continue;
                };
                if still || is_calling {
                    queue.walk = Some(target);
                } else if !matches!(*order, Order::Cast { .. })
                    && position.0.distance(target) > HERE
                {
                    order.set_if_neq(Order::None);
                    if is_last_walk {
                        mover.head_to(&map, position.0, target);
                    }
                }
            }
            PlayerCommand::Cast { spell, aim } => {
                let Some(point) = on_map(aim.point) else {
                    continue;
                };
                if inventory.knows(spell, is_riding)
                    && mana.affords(spell.runic_def(inventory.weapon_rune(is_riding)))
                    && cooldowns.remaining(spell) <= CAST_BUFFER
                {
                    queue.cast = Some((spell, Aim { point, ..aim }, CAST_BUFFER));
                }
            }
            PlayerCommand::ReleaseSpell { spell } => {
                // A tap can come before the spell starts: then it never does.
                if queue.cast.is_some_and(|(queued, ..)| queued == spell) {
                    queue.cast = None;
                }
                let held = channel
                    .filter(|channel| channel.spell == spell && spell.runic_def(channel.rune).held);
                if let Some(held) = held {
                    cancel_channel(&mut commands, entity, held, shove, &spells);
                    cancelled.insert(entity);
                }
            }
            PlayerCommand::Attack(unit) => {
                if unit != entity {
                    queue.walk = None;
                    order.set_if_neq(Order::Attack(unit));
                }
            }
            PlayerCommand::Stop => {
                cancel(&mut commands, entity, channel, shove, &spells);
                cancelled.insert(entity);
                commands.entity(entity).remove::<(Gathering, Using)>();
                *queue = Queue::default();
                order.set_if_neq(Order::None);
                mover.stop();
            }
            PlayerCommand::OpenChest => {
                order.set_if_neq(Order::OpenChest);
            }
            PlayerCommand::OpenVault => {
                queue.walk = None;
                order.set_if_neq(Order::OpenVault);
            }
            PlayerCommand::Use(fixture) => {
                queue.walk = None;
                order.set_if_neq(Order::Use(fixture));
            }
            PlayerCommand::OpenSack(sack) => {
                queue.walk = None;
                order.set_if_neq(Order::OpenSack(sack));
            }
            // In the order they arrive: who comes first, takes.
            PlayerCommand::Take(what) => {
                let near = at_sack
                    .and_then(|open| sacks.get_mut(open.sack).ok())
                    .filter(|(place, _)| position.0.distance(place.0) <= WALK_AWAY);
                let Some((_, mut content)) = near else {
                    continue;
                };
                let numbers = match what {
                    Taking::Item(number) => vec![number],
                    Taking::Gold => Vec::new(),
                    Taking::All => content.numbers(),
                };
                if !matches!(what, Taking::Item(_)) && content.gold() > 0 {
                    content.give_gold(&mut gold);
                }
                for number in numbers {
                    match content.find(number) {
                        // What does not fit stays there, and nothing changes.
                        Some(item) if inventory.has_room(item) => {
                            content.give(number, player.id, &mut inventory);
                        }
                        Some(_) => {}
                        None if content.was_taken_by(number, player.id) => {}
                        None => commands.queue(move |world: &mut World| {
                            tell(world, entity, "Già preso da qualcun altro");
                        }),
                    }
                }
            }
            PlayerCommand::Talk(npc) => {
                queue.walk = None;
                order.set_if_neq(Order::Talk(npc));
            }
            PlayerCommand::Craft(item) => {
                // The name is the one the server knows: nobody signs for others.
                let signature = Signature::new(&player.name);
                let rarity = Rarity::draw(rng.unit());
                if let Some(AtCrafter(crafter)) = at_crafter
                    && let Ok((after, left)) =
                        craft_drawn(&inventory, *gold, item, *crafter, signature, rarity)
                {
                    *inventory = after;
                    let paid = gold.0 - left.0;
                    if paid > 0 {
                        *gold = left;
                        ledger.count(GoldReason::Shops, paid);
                    }
                }
            }
            PlayerCommand::Explore(dungeon, level) => {
                if at_crafter.is_some_and(|at| at.0.def().opens_dungeons) {
                    commands.queue(move |world: &mut World| {
                        explore(world, entity, dungeon, level);
                    });
                }
            }
            PlayerCommand::Gather(at) => {
                if map.vein(at).is_some() {
                    queue.walk = None;
                    order.set_if_neq(Order::Gather(at));
                }
            }
            // Whether it can be done, the siege says on the way.
            PlayerCommand::Strike(target) => {
                queue.walk = None;
                queue.cast = None;
                order.set_if_neq(Order::Strike(target));
            }
            PlayerCommand::PassGate(slot) => {
                queue.walk = None;
                queue.cast = None;
                order.set_if_neq(Order::PassGate(slot));
            }
            PlayerCommand::Claim => {
                if !is_claiming {
                    queue.walk = None;
                    queue.cast = None;
                    order.set_if_neq(Order::Claim);
                }
            }
            // The mounts read it on their own, and so do the returns and the
            // rest of the siege.
            PlayerCommand::Mount
            | PlayerCommand::Respawn
            | PlayerCommand::GiveUp
            | PlayerCommand::RaiseBanner
            | PlayerCommand::DeclareSiege
            | PlayerCommand::Build(_) => {}
            // Served above: here only for the dead, who were skipped already.
            PlayerCommand::BuyRune(_) | PlayerCommand::Repair { .. } => {}
        }
    }
}

/// Says why something did not go into a tab, or only a part of it.
fn tell_moved(commands: &mut Commands, player: Entity, moved: Result<bool, MoveRefusal>) {
    let text = match moved {
        Ok(true) => TOO_HEAVY,
        // Where it is not allowed, the item simply stays in its place.
        Ok(false) | Err(MoveRefusal::Impossible) => return,
        Err(refusal) => refusal.message(),
    };
    commands.queue(move |world: &mut World| {
        tell(world, player, text);
    });
}

/// A cast has not been paid for yet. A channel has, and loses its remaining steps.
fn cancel(
    commands: &mut Commands,
    caster: Entity,
    channel: Option<&Channeling>,
    shove: Option<&Shove>,
    spells: &Query<(Entity, &ActiveSpell)>,
) {
    commands.entity(caster).remove::<Casting>();
    if let Some(channel) = channel {
        cancel_channel(commands, caster, channel, shove, spells);
    }
}
