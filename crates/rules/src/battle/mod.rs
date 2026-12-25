//! Capture the points: two teams on an island in the sky, three towers, and the
//! points that each team tries not to lose. One battle at a time.

use bevy::{platform::collections::HashMap, prelude::*};
use bevy_replicon::prelude::*;
use serde::{Deserialize, Serialize};

pub mod teams;
pub mod towers;

use crate::{
    GameSet,
    actors::{
        Mover, Player, Position, movement,
        player::{self, Order, Queue, Respawning},
    },
    combat::{
        cast::{ActiveSpell, Casting, Cooldowns},
        damage::{Dead, Died, Health, Shielded},
        definition::Side,
        fight::{Blow, Fight, InCombat},
        status::Statuses,
    },
    config::{BASE_RADIUS, BATTLE_POINTS, BATTLE_TIME, DEATH_POINTS, GATHERING_TIME, RESULT_TIME},
    items::chest::AtChest,
    net::Controller,
    social::{Party, tell},
    world::island::ISLAND,
};
use towers::Tower;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Team {
    Blue,
    Red,
}

impl Team {
    pub const ALL: [Self; 2] = [Self::Blue, Self::Red];

    pub fn other(self) -> Self {
        match self {
            Self::Blue => Self::Red,
            Self::Red => Self::Blue,
        }
    }

    pub fn base(self) -> Vec2 {
        ISLAND.bases[self as usize]
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Blue => "Azzurri",
            Self::Red => "Rossi",
        }
    }
}

/// Waits for a battle. Lower numbers came first.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Queued(u32);

/// Where the player was before the battle: the only place worth saving.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct ReturnPoint(pub Vec2);

/// What a player did in the battle.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Score {
    pub kills: u16,
    pub deaths: u16,
    pub damage: f32,
    pub healing: f32,
    pub towers: u16,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    /// Not enough people.
    #[default]
    Empty,
    Gathering,
    Fighting,
    /// With the winner, if there is one.
    Over(Option<Team>),
}

/// The only battle. Clients receive a copy.
#[derive(Resource, Message, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Battle {
    pub phase: Phase,
    /// Seconds left in this phase.
    pub clock: f32,
    /// Blue first, like everything that has one value for each team.
    pub points: [u16; 2],
    pub towers: [Tower; 3],
    pub queued: u16,
    #[serde(skip)]
    since_damage: f32,
}

impl Default for Battle {
    fn default() -> Self {
        Self {
            phase: Phase::Empty,
            clock: 0.0,
            points: [BATTLE_POINTS; 2],
            towers: [Tower::default(); 3],
            queued: 0,
            since_damage: 0.0,
        }
    }
}

impl Battle {
    fn lose(&mut self, team: Team, points: u16) {
        let left = &mut self.points[team as usize];
        *left = left.saturating_sub(points);
    }

    /// How the battle ends with these people still in it, or `None` if it goes on.
    fn verdict(&self, people: [usize; 2]) -> Option<Option<Team>> {
        let [blue, red] = self.points;
        let winner = |blue: usize, red: usize| match blue.cmp(&red) {
            std::cmp::Ordering::Greater => Some(Team::Blue),
            std::cmp::Ordering::Less => Some(Team::Red),
            std::cmp::Ordering::Equal => None,
        };
        if people.contains(&0) {
            // Whoever stayed wins, whatever the points.
            Some(winner(people[0], people[1]))
        } else if self.points.contains(&0) || self.clock <= 0.0 {
            Some(winner(blue.into(), red.into()))
        } else {
            None
        }
    }
}

/// One line of the table of a battle.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Standing {
    pub name: String,
    pub team: Team,
    pub score: Score,
}

#[derive(Message, Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Standings(pub Vec<Standing>);

#[derive(Resource, Default)]
struct LastTicket(u32);

pub(crate) struct BattlePlugin;

impl Plugin for BattlePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Battle>()
            .init_resource::<Standings>()
            .init_resource::<LastTicket>()
            .add_systems(
                FixedUpdate,
                (
                    guard_bases.in_set(GameSet::Move).after(movement::separate),
                    (
                        count_blows,
                        count_deaths,
                        towers::hold_towers,
                        gather,
                        advance,
                    )
                        .chain()
                        .in_set(GameSet::Aftermath)
                        .before(player::respawn),
                ),
            );
    }
}

/// A person asks to play the next battle.
pub(crate) fn join(world: &mut World, player: Entity) {
    if world.get::<Team>(player).is_some() || world.get::<Queued>(player).is_some() {
        return;
    }
    let mut last = world.resource_mut::<LastTicket>();
    last.0 = last.0.wrapping_add(1);
    let ticket = Queued(last.0);
    world.entity_mut(player).insert(ticket);
    tell(world, player, "Sei in coda per la battaglia");
}

/// A person gives up, before or during the battle.
pub(crate) fn leave(world: &mut World, player: Entity) {
    if world.entity_mut(player).take::<Queued>().is_some() {
        tell(world, player, "Non sei più in coda");
    } else if world.get::<Team>(player).is_some() {
        go_home(world, player);
    }
}

/// Moves a player and makes them as good as new, without anything pending.
fn renew(world: &mut World, player: Entity, to: Vec2) {
    // Some spells follow who cast them, or who they were aimed at.
    let pending: Vec<Entity> = world
        .query::<(Entity, &ActiveSpell)>()
        .iter(world)
        .filter(|(_, spell)| spell.caster == player || spell.aim.unit == Some(player))
        .map(|(entity, _)| entity)
        .collect();
    for spell in pending {
        world.despawn(spell);
    }
    let mut player = world.entity_mut(player);
    player
        .remove::<(Casting, AtChest, InCombat, Dead, Respawning, Shielded)>()
        .insert((
            Position(to),
            Mover::default(),
            Order::None,
            Queue::default(),
            Fight::default(),
        ));
    if let Some(mut health) = player.get_mut::<Health>() {
        health.current = health.max;
    }
    if let Some(mut statuses) = player.get_mut::<Statuses>() {
        statuses.clear();
    }
    if let Some(mut cooldowns) = player.get_mut::<Cooldowns>() {
        cooldowns.clear();
    }
}

fn enter(world: &mut World, player: Entity, team: Team, spot: Vec2) {
    let Some(position) = world.get::<Position>(player).copied() else {
        return;
    };
    renew(world, player, spot);
    world.entity_mut(player).remove::<Queued>().insert((
        team,
        Score::default(),
        ReturnPoint(position.0),
    ));
}

fn go_home(world: &mut World, player: Entity) {
    let Some(home) = world.get::<ReturnPoint>(player).copied() else {
        return;
    };
    renew(world, player, home.0);
    world
        .entity_mut(player)
        .remove::<(Team, Score, ReturnPoint)>();
}

/// Places inside a base, so that companions do not start on top of each other.
fn spot(team: Team, index: usize) -> Vec2 {
    let angle = index as f32 * 2.4;
    team.base() + Vec2::from_angle(angle) * (index as f32).sqrt() * 1.4
}

type Waiting<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Queued,
        &'static Controller,
        Option<&'static Party>,
        Has<InCombat>,
        Has<Dead>,
    ),
>;

fn gather(mut commands: Commands, time: Res<Time>, mut battle: ResMut<Battle>, waiting: Waiting) {
    let queued = waiting.iter().len() as u16;
    if battle.queued != queued {
        battle.queued = queued;
    }
    let mut ready = Vec::new();
    for (entity, ticket, controller, party, is_fighting, is_dead) in &waiting {
        if controller.0.is_none() {
            // The connection was lost.
            commands.entity(entity).remove::<Queued>();
        } else if !is_fighting && !is_dead {
            ready.push((*ticket, entity, party.copied()));
        }
    }
    if !matches!(battle.phase, Phase::Empty | Phase::Gathering) {
        return;
    }
    ready.sort_unstable_by_key(|(ticket, ..)| *ticket);
    let teams = form_teams(&ready);
    match (battle.phase, teams) {
        (Phase::Empty, Some(_)) => {
            battle.phase = Phase::Gathering;
            battle.clock = GATHERING_TIME;
        }
        (Phase::Gathering, None) => battle.phase = Phase::Empty,
        (Phase::Gathering, Some(teams)) => {
            battle.clock -= time.delta_secs();
            if battle.clock > 0.0 {
                return;
            }
            *battle = Battle {
                phase: Phase::Fighting,
                clock: BATTLE_TIME,
                queued,
                ..default()
            };
            for (team, players) in Team::ALL.into_iter().zip(teams) {
                for (index, player) in players.into_iter().enumerate() {
                    commands.queue(move |world: &mut World| {
                        enter(world, player, team, spot(team, index));
                    });
                }
            }
        }
        _ => {}
    }
}

/// People of the same party stay together.
fn form_teams(ready: &[(Queued, Entity, Option<Party>)]) -> Option<[Vec<Entity>; 2]> {
    let mut groups: Vec<Vec<Entity>> = Vec::new();
    let mut parties: HashMap<Party, usize> = HashMap::default();
    for &(_, player, party) in ready {
        let known = party.and_then(|party| parties.get(&party).copied());
        if let Some(group) = known {
            groups[group].push(player);
        } else {
            if let Some(party) = party {
                parties.insert(party, groups.len());
            }
            groups.push(vec![player]);
        }
    }
    let sizes: Vec<usize> = groups.iter().map(Vec::len).collect();
    let choice = teams::split(&sizes)?;
    let mut teams = [Vec::new(), Vec::new()];
    for (group, team) in groups.into_iter().zip(choice) {
        if let Some(team) = team {
            teams[team as usize].extend(group);
        }
    }
    Some(teams)
}

fn advance(
    mut commands: Commands,
    time: Res<Time>,
    mut battle: ResMut<Battle>,
    people: Query<(Entity, &Team), With<Player>>,
) {
    match battle.phase {
        Phase::Empty | Phase::Gathering => {}
        Phase::Fighting => {
            battle.clock -= time.delta_secs();
            let mut count = [0; 2];
            for (_, team) in &people {
                count[*team as usize] += 1;
            }
            if let Some(winner) = battle.verdict(count) {
                battle.phase = Phase::Over(winner);
                battle.clock = RESULT_TIME;
            }
        }
        Phase::Over(_) => {
            battle.clock -= time.delta_secs();
            if battle.clock <= 0.0 {
                *battle = Battle {
                    queued: battle.queued,
                    ..default()
                };
                for (player, _) in &people {
                    commands.queue(move |world: &mut World| go_home(world, player));
                }
            }
        }
    }
}

type Guarded<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Team,
        &'static mut Position,
        &'static mut Mover,
        Has<Shielded>,
    ),
    Without<Dead>,
>;

/// A base protects its team, and the opponents cannot enter.
fn guard_bases(mut commands: Commands, battle: Res<Battle>, mut players: Guarded) {
    for (entity, team, mut position, mut mover, is_shielded) in &mut players {
        let closed = team.other().base();
        let offset = position.0 - closed;
        if offset.length() < BASE_RADIUS {
            let way = offset
                .try_normalize()
                .unwrap_or_else(|| (ISLAND.center - closed).normalize());
            position.0 = closed + way * (BASE_RADIUS + 0.01);
            mover.stop();
        }
        // Nobody can be hurt once the battle is over.
        let is_safe = matches!(battle.phase, Phase::Over(_))
            || position.0.distance(team.base()) <= BASE_RADIUS;
        if is_safe && !is_shielded {
            commands.entity(entity).insert(Shielded);
        } else if !is_safe && is_shielded {
            commands.entity(entity).remove::<Shielded>();
        }
    }
}

fn count_blows(battle: Res<Battle>, mut blows: MessageReader<Blow>, mut scores: Query<&mut Score>) {
    if battle.phase != Phase::Fighting {
        blows.clear();
        return;
    }
    for blow in blows.read() {
        if scores.contains(blow.target)
            && let Ok(mut score) = scores.get_mut(blow.author)
        {
            if blow.side == Side::Hostile {
                score.damage += blow.lost;
            }
            score.healing += blow.restored;
        }
    }
}

fn count_deaths(
    mut battle: ResMut<Battle>,
    mut deaths: MessageReader<Died>,
    mut players: Query<(&Team, &Fight, &mut Score)>,
) {
    if battle.phase != Phase::Fighting {
        deaths.clear();
        return;
    }
    for death in deaths.read() {
        let Ok((team, fight, mut score)) = players.get_mut(death.0) else {
            continue;
        };
        let (team, foe) = (*team, fight.foe);
        score.deaths += 1;
        battle.lose(team, DEATH_POINTS);
        if let Some(foe) = foe
            && let Ok((other, _, mut score)) = players.get_mut(foe)
            && *other != team
        {
            score.kills += 1;
        }
    }
}

/// Points and towers go to who is fighting, five times per second. The others
/// only need to know who waits and whether the island is free.
pub(crate) fn tell_battle(
    time: Res<Time>,
    battle: Res<Battle>,
    fighters: Query<&Controller, With<Team>>,
    newcomers: Query<Entity, Added<AuthorizedClient>>,
    mut told: Local<Option<(Phase, u16)>>,
    mut since: Local<f32>,
    mut outbox: MessageWriter<ToClients<Battle>>,
) {
    const WAIT: f32 = 0.2;
    let mut tell = |targets| {
        outbox.write(ToClients {
            targets,
            message: battle.clone(),
        });
    };
    *since += time.delta_secs();
    let state = (battle.phase, battle.queued);
    if *told != Some(state) {
        *told = Some(state);
        *since = 0.0;
        tell(SendTargets::CLIENTS_ONLY);
        return;
    }
    for client in &newcomers {
        tell(SendTargets::Single(client.into()));
    }
    if *since >= WAIT {
        *since = 0.0;
        for client in fighters.iter().filter_map(|controller| controller.0) {
            tell(SendTargets::Single(client));
        }
    }
}

pub(crate) fn tell_standings(
    scores: Query<(&Player, &Team, &Score, &Controller)>,
    mut outbox: MessageWriter<ToClients<Standings>>,
) {
    if scores.is_empty() {
        return;
    }
    let mut lines: Vec<Standing> = scores
        .iter()
        .map(|(player, team, score, _)| Standing {
            name: player.name.clone(),
            team: *team,
            score: *score,
        })
        .collect();
    lines.sort_by(|a, b| {
        let order = |line: &Standing| (line.score.kills, line.score.towers);
        order(b).cmp(&order(a)).then_with(|| a.name.cmp(&b.name))
    });
    for (.., controller) in &scores {
        if let Some(client) = controller.0 {
            outbox.write(ToClients {
                targets: SendTargets::Single(client),
                message: Standings(lines.clone()),
            });
        }
    }
}

/// On a client: keeps the last news, and lets the clock run.
pub(crate) fn hear_battle(
    time: Res<Time>,
    mut news: MessageReader<Battle>,
    mut lines: MessageReader<Standings>,
    mut battle: ResMut<Battle>,
    mut standings: ResMut<Standings>,
) {
    if let Some(news) = news.read().last() {
        *battle = news.clone();
    } else {
        battle.clock = (battle.clock - time.delta_secs()).max(0.0);
    }
    if let Some(news) = lines.read().last() {
        *standings = news.clone();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_battle_ends_when_it_should() {
        let mut battle = Battle {
            phase: Phase::Fighting,
            clock: 10.0,
            ..default()
        };
        assert_eq!(battle.verdict([1, 1]), None);
        battle.lose(Team::Blue, BATTLE_POINTS - 1);
        assert_eq!(battle.verdict([1, 1]), None);
        // Nobody left on one side: points do not matter.
        assert_eq!(battle.verdict([1, 0]), Some(Some(Team::Blue)));
        assert_eq!(battle.verdict([0, 0]), Some(None));
        // Points never go below zero.
        battle.lose(Team::Blue, 10);
        assert_eq!(battle.points[0], 0);
        assert_eq!(battle.verdict([1, 1]), Some(Some(Team::Red)));
        battle.lose(Team::Red, BATTLE_POINTS);
        assert_eq!(battle.verdict([1, 1]), Some(None));

        let mut late = Battle {
            phase: Phase::Fighting,
            clock: 0.0,
            ..default()
        };
        assert_eq!(late.verdict([1, 1]), Some(None));
        late.lose(Team::Red, 1);
        assert_eq!(late.verdict([1, 1]), Some(Some(Team::Blue)));
    }
}
