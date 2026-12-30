//! What the server does with its guilds on its own, and what it tells.

use bevy::{
    platform::collections::{HashMap, HashSet},
    prelude::*,
};
use bevy_replicon::prelude::*;

use super::{GuildTag, Guilds, LogEvent, view::GuildNews, view::GuildView};
use crate::{actors::Player, market::now, net::Controller, social::tell};

/// Seconds between two looks for leaders who do not play any more.
const ABSENCE_EVERY: f32 = 3600.0;
/// Seconds at least between two copies of a guild sent to its members.
const NEWS_EVERY: f32 = 0.5;

/// Characters that somebody is playing.
fn online(players: &Query<(Entity, &Player, &Controller)>) -> HashMap<u64, (Entity, ClientId)> {
    players
        .iter()
        .filter_map(|(entity, player, controller)| Some((player.id, (entity, controller.0?))))
        .collect()
}

/// Who enters or leaves the world was seen now. Who was put out of a guild while
/// away reads it on entering.
pub(super) fn watch_presence(
    mut commands: Commands,
    mut guilds: ResMut<Guilds>,
    players: Query<(Entity, &Player, &Controller)>,
    mut there: Local<HashSet<u64>>,
) {
    let online = online(&players);
    if online.len() == there.len() && online.keys().all(|id| there.contains(id)) {
        return;
    }
    let now = now();
    for (&person, &(entity, _)) in &online {
        if there.contains(&person) {
            continue;
        }
        guilds.seen(person, now);
        if let Some(guild) = guilds.take_expelled(person) {
            let text = format!("Non fai più parte della gilda {guild}");
            commands.queue(move |world: &mut World| tell(world, entity, text));
        }
    }
    for &person in there.iter() {
        if !online.contains_key(&person) {
            guilds.seen(person, now);
        }
    }
    *there = online.into_keys().collect();
}

/// When the guilds arrive, and then once an hour.
pub(super) fn replace_absent_leaders(
    mut commands: Commands,
    time: Res<Time>,
    mut guilds: ResMut<Guilds>,
    players: Query<(Entity, &Player, &Controller)>,
    mut next: Local<f32>,
) {
    let seconds = time.elapsed_secs();
    if seconds < *next || guilds.all.is_empty() {
        return;
    }
    *next = seconds + ABSENCE_EVERY;
    let online = online(&players);
    let now = now();
    let ids: Vec<_> = guilds.all.keys().copied().collect();
    for id in ids {
        let Some(guild) = guilds.all.get(&id) else {
            continue;
        };
        let mut changed = guild.clone();
        let Some((old, heir)) =
            changed.replace_absent_leader(now, |person| online.contains_key(&person))
        else {
            continue;
        };
        let name_of = |person| changed.member(person).map(|member| member.name.clone());
        let (Some(old), Some(new)) = (name_of(old), name_of(heir)) else {
            continue;
        };
        let text = format!("{new} è il nuovo Capo della gilda");
        for member in &changed.members {
            if let Some(&(entity, _)) = online.get(&member.id) {
                let text = text.clone();
                commands.queue(move |world: &mut World| tell(world, entity, text));
            }
        }
        guilds.insert(changed);
        guilds.log_at(id, &old, LogEvent::CommandGiven { who: new }, now);
    }
}

/// Puts on every player the tag of their guild.
pub(super) fn wear_tags(
    mut commands: Commands,
    guilds: Res<Guilds>,
    newcomers: Query<(), Added<Player>>,
    players: Query<(Entity, &Player, Option<&GuildTag>)>,
) {
    if !guilds.is_changed() && newcomers.is_empty() {
        return;
    }
    let tags: HashMap<u64, GuildTag> = guilds
        .iter()
        .flat_map(|guild| {
            let tag = GuildTag {
                id: guild.id,
                name: guild.name.clone(),
                color: guild.color,
                emblem: guild.emblem,
            };
            guild
                .members
                .iter()
                .map(move |member| (member.id, tag.clone()))
        })
        .collect();
    for (entity, player, worn) in &players {
        let tag = tags.get(&player.id);
        if tag == worn {
            continue;
        }
        match tag {
            Some(tag) => commands.entity(entity).insert(tag.clone()),
            None => commands.entity(entity).remove::<GuildTag>(),
        };
    }
}

/// What a client was told last.
#[derive(Default)]
pub(crate) struct Told {
    views: HashMap<ClientId, (u64, Option<GuildView>)>,
    is_stale: bool,
    next: f32,
}

/// Each member receives the guild when what they may see of it changed.
pub(crate) fn tell_guilds(
    time: Res<Time>,
    guilds: Res<Guilds>,
    players: Query<(Entity, &Player, &Controller)>,
    changed: Query<(), Changed<Controller>>,
    mut told: Local<Told>,
    mut outbox: MessageWriter<ToClients<GuildNews>>,
) {
    let online = online(&players);
    let has_left = told
        .views
        .iter()
        .any(|(client, (person, _))| online.get(person).is_none_or(|(_, now)| now != client));
    told.is_stale |= guilds.is_changed() || !changed.is_empty() || has_left;
    let seconds = time.elapsed_secs();
    if !told.is_stale || seconds < told.next {
        return;
    }
    told.is_stale = false;
    told.next = seconds + NEWS_EVERY;
    let mut views = HashMap::default();
    for (&person, &(_, client)) in &online {
        let view = guilds
            .of_member(person)
            .and_then(|guild| GuildView::of(guild, person, |other| online.contains_key(&other)));
        let last = told
            .views
            .get(&client)
            .filter(|(last, _)| *last == person)
            .map(|(_, view)| view);
        // Who has no guild and never had one needs no news.
        if last.map_or(view.is_some(), |last| *last != view) {
            outbox.write(ToClients {
                targets: SendTargets::Single(client),
                message: GuildNews::Own(view.clone().map(Box::new)),
            });
        }
        views.insert(client, (person, view));
    }
    told.views = views;
}
