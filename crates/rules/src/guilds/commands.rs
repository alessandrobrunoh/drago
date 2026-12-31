//! The answer to each [`GuildCommand`]. A request can come from a changed
//! program: who asks is found from the connection, and everything else is
//! checked.

use std::collections::VecDeque;

use bevy::{ecs::message::MessageCursor, platform::collections::HashMap, prelude::*};
use bevy_replicon::prelude::*;
use drago_content::ItemId;

use super::{
    Guild, GuildCommand, GuildId, GuildMember, GuildRefusal, Guilds,
    guild::is_guild_name,
    log::LogEvent,
    roles::{Deed, Permission, RoleId},
    view::GuildNews,
};
use crate::{
    actors::Player,
    config::{
        GUILD_MEMBERS, GUILD_PRICE, GUILD_REQUESTS, GUILD_REQUESTS_TIME, INVITATION_TIME,
        TAB_COLOR_COUNT,
    },
    gold::{Gold, GoldReason, Ledger},
    items::tabs::{LastTab, Tab, TabLook},
    market::now,
    net::Controller,
    social::{find, may_talk, tell},
};

/// Requests read from each person in a single step.
const MOST_REQUESTS: usize = 8;
/// The tab that a new guild has for free.
const FIRST_TAB: &str = "Per tutti";

/// When the last requests of a player were made.
#[derive(Component, Debug, Default)]
pub(super) struct Asking(VecDeque<f32>);

impl Asking {
    /// Whether one more is allowed now; if so it is counted.
    fn allows(&mut self, now: f32) -> bool {
        while self
            .0
            .front()
            .is_some_and(|at| now - at >= GUILD_REQUESTS_TIME)
        {
            self.0.pop_front();
        }
        let is_allowed = self.0.len() < GUILD_REQUESTS;
        if is_allowed {
            self.0.push_back(now);
        }
        is_allowed
    }
}

/// An invitation without an answer yet.
#[derive(Component, Debug)]
pub(super) struct Invited {
    by: u64,
    guild: GuildId,
    left: f32,
}

pub(super) fn expire_invitations(
    mut commands: Commands,
    time: Res<Time>,
    mut invited: Query<(Entity, &mut Invited)>,
) {
    for (entity, mut invited) in &mut invited {
        invited.left -= time.delta_secs();
        if invited.left <= 0.0 {
            commands.entity(entity).remove::<Invited>();
        }
    }
}

pub(super) fn answer_requests(
    world: &mut World,
    mut cursor: Local<MessageCursor<FromClient<GuildCommand>>>,
    mut counts: Local<HashMap<ClientId, usize>>,
) {
    let inbox = world.resource::<Messages<FromClient<GuildCommand>>>();
    if cursor.is_empty(inbox) {
        return;
    }
    counts.clear();
    let requests: Vec<_> = cursor
        .read(inbox)
        .filter(|request| {
            let count = counts.entry(request.client_id).or_default();
            *count += 1;
            *count <= MOST_REQUESTS
        })
        .cloned()
        .collect();
    for FromClient { client_id, message } in requests {
        let Some(player) = find(world, |_, controller| controller.0 == Some(client_id)) else {
            continue;
        };
        let seconds = world.resource::<Time>().elapsed_secs();
        let is_allowed = world
            .get_mut::<Asking>(player)
            .is_some_and(|mut asking| asking.allows(seconds));
        if !is_allowed {
            continue;
        }
        let Some(who) = world.get::<Player>(player).cloned() else {
            continue;
        };
        answer(world, player, &who, message);
    }
}

fn send(world: &mut World, to: Entity, news: GuildNews) {
    if let Some(client) = world.get::<Controller>(to).and_then(|it| it.0) {
        world.write_message(ToClients {
            targets: SendTargets::Single(client),
            message: news,
        });
    }
}

/// The character, when somebody is playing it.
fn online(world: &mut World, person: u64) -> Option<Entity> {
    find(world, |player, controller| {
        player.id == person && controller.0.is_some()
    })
}

/// A line of the game for every member who is playing.
fn tell_guild(world: &mut World, guild: GuildId, text: &str) {
    let Some(guild) = world.resource::<Guilds>().get(guild) else {
        return;
    };
    let members: Vec<u64> = guild.members.iter().map(|member| member.id).collect();
    for member in members {
        if let Some(entity) = online(world, member) {
            tell(world, entity, text);
        }
    }
}

/// Tells somebody who has just been put out: now if they are playing, on their
/// next entrance otherwise.
fn tell_out(world: &mut World, person: u64, guild: &str, text: String) {
    match online(world, person) {
        Some(entity) => tell(world, entity, text),
        None => world.resource_mut::<Guilds>().note_expelled(person, guild),
    }
}

fn answer(world: &mut World, player: Entity, who: &Player, command: GuildCommand) {
    let is_answer = matches!(command, GuildCommand::Answer { .. });
    let result = match command {
        GuildCommand::DepositGold { amount } => transfer_gold(world, player, who, amount, false),
        GuildCommand::WithdrawGold { amount } => transfer_gold(world, player, who, amount, true),
        GuildCommand::Create {
            name,
            color,
            emblem,
        } => create(world, player, who, &name, color, emblem),
        GuildCommand::Invite { name } => {
            // Invitations count with the messages of the chat.
            if !may_talk(world, player) {
                return;
            }
            invite(world, who, &name)
        }
        GuildCommand::Answer { accepts } => answer_invitation(world, player, who, accepts),
        GuildCommand::Leave => leave(world, player, who),
        GuildCommand::Disband => disband(world, who),
        GuildCommand::ReadLog { before } => match read_log(world, who, before) {
            Ok((lines, is_last)) => {
                send(world, player, GuildNews::Log { lines, is_last });
                return;
            }
            Err(refusal) => Err(refusal),
        },
        command => change(world, who, command),
    };
    let answer = result.map_err(|refusal| refusal.message().to_owned());
    // The window of who answers an invitation may be closed.
    if is_answer && let Err(message) = &answer {
        tell(world, player, message.clone());
    }
    send(world, player, GuildNews::Answer(answer));
}

fn transfer_gold(
    world: &mut World,
    player: Entity,
    who: &Player,
    amount: u64,
    withdraw: bool,
) -> Result<String, GuildRefusal> {
    if amount == 0 {
        return Err(GuildRefusal::BadAmount);
    }
    let id = guild_of(world, who.id)?;
    let guild = world
        .resource::<Guilds>()
        .get(id)
        .ok_or(GuildRefusal::NoGuild)?;
    let gold = world.get::<Gold>(player).ok_or(GuildRefusal::NoGold)?.0;
    let (wallet, treasury) = if withdraw {
        if !guild.has(who.id, Permission::WithdrawGold) {
            return Err(GuildRefusal::NotAllowed);
        }
        (
            gold.checked_add(amount).ok_or(GuildRefusal::BadAmount)?,
            guild
                .treasury
                .checked_sub(amount)
                .ok_or(GuildRefusal::NoTreasuryGold)?,
        )
    } else {
        (
            gold.checked_sub(amount).ok_or(GuildRefusal::NoGold)?,
            guild
                .treasury
                .checked_add(amount)
                .ok_or(GuildRefusal::BadAmount)?,
        )
    };
    if wallet > i64::MAX as u64 || treasury > i64::MAX as u64 {
        return Err(GuildRefusal::BadAmount);
    }
    world.resource_mut::<Guilds>().get_mut(id).unwrap().treasury = treasury;
    world.get_mut::<Gold>(player).unwrap().0 = wallet;
    world.resource_mut::<Guilds>().log(
        id,
        &who.name,
        LogEvent::GoldTransferred {
            gold: amount,
            withdrew: withdraw,
        },
    );
    Ok(if withdraw {
        format!("Hai prelevato {amount} Gold")
    } else {
        format!("Hai depositato {amount} Gold")
    })
}

fn guild_of(world: &World, person: u64) -> Result<GuildId, GuildRefusal> {
    let guilds = world.resource::<Guilds>();
    guilds.id_of(person).ok_or(GuildRefusal::NoGuild)
}

fn guild_named(world: &World, id: GuildId) -> String {
    let guild = world.resource::<Guilds>().get(id);
    guild.map(|guild| guild.name.clone()).unwrap_or_default()
}

fn create(
    world: &mut World,
    player: Entity,
    who: &Player,
    name: &str,
    color: u8,
    emblem: ItemId,
) -> Result<String, GuildRefusal> {
    let guilds = world.resource::<Guilds>();
    if guilds.of_member(who.id).is_some() {
        return Err(GuildRefusal::AlreadyIn);
    }
    if !is_guild_name(name) {
        return Err(GuildRefusal::BadName);
    }
    if color >= TAB_COLOR_COUNT {
        return Err(GuildRefusal::BadColor);
    }
    if !guilds.is_name_free(name) {
        return Err(GuildRefusal::NameTaken);
    }
    let has_gold = world
        .get_mut::<Gold>(player)
        .is_some_and(|mut gold| gold.0 >= GUILD_PRICE && gold.take(GUILD_PRICE));
    if !has_gold {
        return Err(GuildRefusal::NoGold);
    }
    world
        .resource_mut::<Ledger>()
        .count(GoldReason::Guilds, GUILD_PRICE);
    let tab = world.resource_mut::<LastTab>().take();
    let now = now();
    let mut guilds = world.resource_mut::<Guilds>();
    let id = guilds.next_id();
    let leader = GuildMember::new(who.id, &who.name, RoleId::LEADER, now);
    let mut guild = Guild::new(id, name, color, emblem, leader, now)?;
    let mut tab = Tab::new(tab, TabLook::new(FIRST_TAB, ItemId::LightWood, 0));
    tab.access = guild.first_access();
    guild.tabs.push(tab);
    guilds.insert(guild);
    guilds.log_at(id, &who.name, LogEvent::Created, now);
    // Who was put out of another one while away has read it by now.
    guilds.take_expelled(who.id);
    Ok(format!("Hai creato la gilda {name}"))
}

fn invite(world: &mut World, who: &Player, wanted: &str) -> Result<String, GuildRefusal> {
    let id = guild_of(world, who.id)?;
    // Names are unique without looking at capital letters.
    let lower = wanted.trim().to_lowercase();
    let guest = find(world, |other, controller| {
        !lower.is_empty() && controller.0.is_some() && other.name.to_lowercase() == lower
    });
    let guilds = world.resource::<Guilds>();
    let guild = guilds.get(id).ok_or(GuildRefusal::NoGuild)?;
    guild.may(who.id, Deed::Invite)?;
    let guest = guest.ok_or(GuildRefusal::NobodyPlaying)?;
    let other = world
        .get::<Player>(guest)
        .ok_or(GuildRefusal::NobodyPlaying)?;
    if other.id == who.id {
        return Err(GuildRefusal::Yourself);
    }
    if guilds.of_member(other.id).is_some() {
        return Err(GuildRefusal::TheyAreIn);
    }
    if guild.members.len() >= GUILD_MEMBERS {
        return Err(GuildRefusal::Full);
    }
    if world.get::<Invited>(guest).is_some() {
        return Err(GuildRefusal::AlreadyInvited);
    }
    let text = format!("Hai invitato {}", other.name);
    let news = GuildNews::Invited {
        by: who.name.clone(),
        guild: guild.name.clone(),
        color: guild.color,
        emblem: guild.emblem,
    };
    world.entity_mut(guest).insert(Invited {
        by: who.id,
        guild: id,
        left: INVITATION_TIME,
    });
    send(world, guest, news);
    Ok(text)
}

fn answer_invitation(
    world: &mut World,
    player: Entity,
    who: &Player,
    accepts: bool,
) -> Result<String, GuildRefusal> {
    let invited = world.entity_mut(player).take::<Invited>();
    let invited = invited.ok_or(GuildRefusal::Expired)?;
    if !accepts {
        if let Some(host) = online(world, invited.by) {
            tell(world, host, format!("{} ha rifiutato l'invito", who.name));
        }
        return Ok("Invito rifiutato".to_owned());
    }
    let now = now();
    let mut guilds = world.resource_mut::<Guilds>();
    if guilds.of_member(who.id).is_some() {
        return Err(GuildRefusal::AlreadyIn);
    }
    // Who invited may have lost the right to, or left, in the meantime.
    let host = guilds
        .get(invited.guild)
        .filter(|guild| guild.may(invited.by, Deed::Invite).is_ok())
        .and_then(|guild| guild.member(invited.by))
        .map(|host| host.name.clone())
        .ok_or(GuildRefusal::Expired)?;
    let person = GuildMember::new(who.id, &who.name, RoleId::RECRUIT, now);
    let event = guilds.change(invited.guild, |guild| guild.join(person, &host))?;
    guilds.log_at(invited.guild, &who.name, event, now);
    guilds.take_expelled(who.id);
    let text = format!("{} entra nella gilda", who.name);
    tell_guild(world, invited.guild, &text);
    let name = guild_named(world, invited.guild);
    Ok(format!("Sei entrato nella gilda {name}"))
}

fn leave(world: &mut World, player: Entity, who: &Player) -> Result<String, GuildRefusal> {
    let id = guild_of(world, who.id)?;
    let name = guild_named(world, id);
    let mut guilds = world.resource_mut::<Guilds>();
    let guild = guilds.get(id).ok_or(GuildRefusal::NoGuild)?;
    if guild.members.len() == 1 {
        // The last one takes the guild with them, and leaves nothing behind.
        if !guild.has_empty_tabs() {
            return Err(GuildRefusal::TabsNotEmpty);
        }
        guilds.remove(id);
        let text = format!("La gilda {name} è stata sciolta");
        tell(world, player, text.clone());
        return Ok(text);
    }
    let heir = guilds.change(id, |guild| guild.leave(who.id))?;
    guilds.log(id, &who.name, LogEvent::Left);
    let heir = heir.and_then(|heir| guilds.get(id)?.member(heir));
    let heir = heir.map(|heir| heir.name.clone());
    if let Some(heir) = &heir {
        let event = LogEvent::CommandGiven { who: heir.clone() };
        guilds.log(id, &who.name, event);
    }
    tell_guild(world, id, &format!("{} lascia la gilda", who.name));
    if let Some(heir) = heir {
        tell_guild(world, id, &format!("{heir} è il nuovo Capo della gilda"));
    }
    let text = format!("Hai lasciato la gilda {name}");
    tell(world, player, text.clone());
    Ok(text)
}

fn disband(world: &mut World, who: &Player) -> Result<String, GuildRefusal> {
    let id = guild_of(world, who.id)?;
    let mut guilds = world.resource_mut::<Guilds>();
    let guild = guilds.get(id).ok_or(GuildRefusal::NoGuild)?;
    guild.may(who.id, Deed::Lead)?;
    if !guild.has_empty_tabs() {
        return Err(GuildRefusal::TabsNotEmpty);
    }
    if guild.treasury != 0 {
        return Err(GuildRefusal::TreasuryNotEmpty);
    }
    let guild = guilds.remove(id).ok_or(GuildRefusal::NoGuild)?;
    let text = format!("La gilda {} è stata sciolta", guild.name);
    for member in &guild.members {
        tell_out(world, member.id, &guild.name, text.clone());
    }
    Ok(text)
}

fn read_log(
    world: &mut World,
    who: &Player,
    before: Option<u64>,
) -> Result<(Vec<super::LogLine>, bool), GuildRefusal> {
    let id = guild_of(world, who.id)?;
    let mut guilds = world.resource_mut::<Guilds>();
    let guild = guilds.get(id).ok_or(GuildRefusal::NoGuild)?;
    guild.may(who.id, Deed::ReadLog)?;
    Ok(guilds.log_page(id, before))
}

/// What only changes a guild that one is in.
fn change(world: &mut World, who: &Player, command: GuildCommand) -> Result<String, GuildRefusal> {
    let id = guild_of(world, who.id)?;
    let actor = who.id;
    let name = guild_named(world, id);
    // Who is about to be put out, and their name.
    let expelled = match command {
        GuildCommand::Expel { member } => {
            let guild = world.resource::<Guilds>().get(id);
            let target = guild.and_then(|guild| guild.member(member));
            target.map(|target| (member, target.name.clone()))
        }
        _ => None,
    };
    let is_new_leader = matches!(command, GuildCommand::GiveCommand { .. });
    let mut guilds = world.resource_mut::<Guilds>();
    let event = guilds.change(id, |guild| match command {
        GuildCommand::Expel { member } => guild.expel(actor, member),
        GuildCommand::SetRole { member, role } => guild.set_role(actor, member, role),
        GuildCommand::GiveCommand { member } => guild.give_command(actor, member),
        GuildCommand::AddRole { name, color } => guild.add_role(actor, &name, color),
        GuildCommand::EditRole {
            role,
            name,
            color,
            permissions,
        } => guild.edit_role(actor, role, &name, color, permissions),
        GuildCommand::MoveRole { role, up } => guild.move_role(actor, role, up),
        GuildCommand::RemoveRole { role } => guild.remove_role(actor, role),
        GuildCommand::SetMessage { text } => guild.set_message(actor, &text),
        GuildCommand::SetLook { color, emblem } => guild.set_look(actor, color, emblem),
        GuildCommand::SetAccess { tab, role, access } => guild.set_access(actor, tab, role, access),
        // Answered before coming here.
        GuildCommand::Create { .. }
        | GuildCommand::Invite { .. }
        | GuildCommand::Answer { .. }
        | GuildCommand::Leave
        | GuildCommand::Disband
        | GuildCommand::ReadLog { .. }
        | GuildCommand::DepositGold { .. }
        | GuildCommand::WithdrawGold { .. } => Err(GuildRefusal::NotAllowed),
    })?;
    guilds.log(id, &who.name, event.clone());
    if let Some((person, target)) = expelled {
        let text = format!("Sei stato espulso dalla gilda {name}");
        tell_out(world, person, &name, text);
        tell_guild(world, id, &format!("{target} è stato espulso dalla gilda"));
    } else if is_new_leader && let LogEvent::CommandGiven { who: leader } = &event {
        tell_guild(world, id, &format!("{leader} è il nuovo Capo della gilda"));
    }
    Ok("Fatto".to_owned())
}
