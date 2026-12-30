//! What travels between server and clients, and who can see it.
//!
//! The server sends the state of the world and clients send [`PlayerCommand`]s,
//! [`SocialCommand`]s and [`MarketCommand`]s.
//! Client and server must register the same things in the same order, so all the
//! registrations are here.
//!
//! Clocks such as cooldowns are sent only when they start: each computer lets
//! them run on its own. Mana, which comes back all the time, does the same.

use bevy::{prelude::*, time::common_conditions::on_timer};
use bevy_replicon::{
    prelude::*,
    server::{increment_tick, server_tick::ServerTick},
};
use serde::{Deserialize, Serialize};
use std::time::Duration;

use crate::{
    actors::{
        ActorKind, Allegiance, Facing, Faction, Player, Position, Stance,
        dragon::{Dragon, DragonState},
        player::{Executing, Order, PlayerCommand, Respawning},
        side_of,
        threat::Prey,
    },
    battle::{self, Battle, Lobby, Queued, Standings, Team},
    combat::{
        cast::{self, ActiveSpell, Casting, Channeling, CombatEvent, Cooldowns, Standing},
        crowd::Focused,
        damage::{Dead, Health, Shielded},
        definition::{Side, Trigger},
        fight::{self, InCombat},
        knocked_out::KnockedOut,
        mana::{self, Mana},
        recap::{DamageRecap, RecapReader},
        shove::Shove,
        stats::Sheet,
        status::{self, Statuses},
    },
    config::STEPS_PER_UPDATE,
    dungeons::{
        Arriving, Boss, Closing, Dungeon, Fixture, Stragglers, Using, copies, doors,
        lighthouse::{Shade, light::Glowing},
        masquerade::{Gaze, Guise},
    },
    fame::Fame,
    gathering::{self, Deposit, Gathering},
    gold::Gold,
    guilds::{self, GuildCommand, GuildNews, GuildTag},
    items::{
        chest::{AtChest, Chest, DungeonChest},
        crafting::AtCrafter,
        inventory::{Held, Inventory, Worn},
        pile::GoldPile,
        sack::{self, AtSack, Sack},
        tabs::{OpenTab, TabList, VaultCommand},
        vault::AtVault,
    },
    market::{MarketCommand, MarketNews},
    mounts::{self, Calling, Near, Parked, Riding},
    siege::{self, Banner, Claiming, Side as SiegeSide, Striking, Territory},
    social::{self, ChatLine, Companions, FriendList, Invitation, Party, Roster, SocialCommand},
    state::AppState,
    world::grid::{Map, chunk_of},
};

/// Tells this game from any other program that knocks on the same port. What is
/// sent is compared separately, and refused if client and server differ. The
/// map is not: whoever changes it must change this number too. That includes the
/// city, who lives in it and where, and the rules of `world/sources.rs` that say
/// what each tile gives. The maps of the dungeons are content, and compared as
/// such, but where their copies are is a rule: see `dungeons/slots.rs`.
pub const PROTOCOL: u64 = 0x0D2A_7015;

/// Chunks around a player whose content is sent to them. One more than those
/// that are drawn, so that things exist before they enter the screen.
const VIEW_RADIUS: i32 = 2;

/// Present on a client while the world it shows belongs to a server.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct Online;

/// Who gives orders to this player. Nobody after a lost connection.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
#[component(immutable)]
pub struct Controller(pub Option<ClientId>);

/// Bag, vault, Gold, values, cooldowns and orders of a player are nobody else's
/// business, and neither is the wait for an animal, the talk with a crafter, the
/// visit to the vault or what is in the sack that they opened. What is worn is
/// told apart, in [`Worn`].
impl VisibilityFilter for Controller {
    type ClientComponent = AuthorizedClient;
    type Scope = (
        Inventory,
        Sheet,
        Cooldowns,
        Order,
        Calling,
        Near,
        AtCrafter,
        AtVault,
        AtSack,
        Gold,
    );

    fn is_visible(&self, client: Entity, _: Option<&Self::ClientComponent>) -> bool {
        self.0 == Some(ClientId::Client(client))
    }
}

/// The client of a player, who alone receives its Fame and the tabs of its
/// vault. The library takes no more components than those that [`Controller`]
/// hides already.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
#[component(immutable)]
struct FameOwner(Option<Entity>);

impl VisibilityFilter for FameOwner {
    type ClientComponent = AuthorizedClient;
    type Scope = (Fame, TabList, OpenTab);

    fn is_visible(&self, client: Entity, _: Option<&Self::ClientComponent>) -> bool {
        self.0 == Some(client)
    }
}

/// Chunk of something that is sent to the clients.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
#[component(immutable)]
struct Spot {
    chunk: IVec2,
    /// Client that sees it wherever it is, because it is their player.
    owner: Option<Entity>,
}

/// Chunk from which a client looks at the world.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
#[component(immutable)]
struct View(IVec2);

impl View {
    fn sees(self, chunk: IVec2) -> bool {
        (self.0 - chunk).abs().max_element() <= VIEW_RADIUS
    }
}

impl VisibilityFilter for Spot {
    type ClientComponent = View;
    type Scope = Entity;

    fn is_visible(&self, client: Entity, view: Option<&View>) -> bool {
        self.owner == Some(client) || view.is_some_and(|view| view.sees(self.chunk))
    }
}

/// Clients that receive a character of the lighthouse: those whose player sees
/// it. The others are not told that it exists, so there is nothing to find in
/// what they receive. Without this a character is seen by distance only.
#[derive(Component, Clone, Debug, PartialEq, Eq)]
#[component(immutable)]
struct Veil(Vec<Entity>);

impl VisibilityFilter for Veil {
    type ClientComponent = AuthorizedClient;
    type Scope = Entity;

    fn is_visible(&self, client: Entity, _: Option<&Self::ClientComponent>) -> bool {
        self.0.contains(&client)
    }
}

/// Tiles within which an enemy notices a trap.
pub const TRAP_SIGHT: f32 = 3.0;

/// Clients that receive a trap: those of who set it and of their companions, and
/// the enemies who came close. A trap hidden only by the drawing could be read
/// by a changed program.
#[derive(Component, Clone, Debug, PartialEq, Eq)]
#[component(immutable)]
struct Buried(Vec<Entity>);

impl VisibilityFilter for Buried {
    type ClientComponent = AuthorizedClient;
    type Scope = Entity;

    fn is_visible(&self, client: Entity, _: Option<&Self::ClientComponent>) -> bool {
        self.0.contains(&client)
    }
}

/// State of dragon and chest, sent to everybody when it changes.
#[derive(Message, Clone, Debug, Serialize, Deserialize)]
struct ArenaNews {
    dragon: DragonState,
    chest: Chest,
}

/// The whole territory, sent to everybody when anything but its clock changes.
#[derive(Message, Clone, Debug, Serialize, Deserialize)]
struct TerritoryNews(Territory);

pub(crate) struct NetPlugin;

impl Plugin for NetPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(RepliconPlugins.set(ServerPlugin {
            tick_schedule: None,
            ..default()
        }));
        // A client with other spells or items would show times and areas that
        // are not those of the server.
        app.world_mut()
            .resource_mut::<ProtocolHasher>()
            .add_custom(drago_content::fingerprint());
        app.replicate_once::<ActorKind>()
            .replicate_once::<Faction>()
            .replicate_once::<Player>()
            .replicate_once::<Dragon>()
            .replicate::<Position>()
            .replicate::<Facing>()
            .replicate::<Health>()
            .replicate::<Mana>()
            .replicate::<Statuses>()
            .replicate::<Casting>()
            .replicate::<Channeling>()
            .replicate::<Standing>()
            .replicate::<Shove>()
            .replicate::<Focused>()
            .replicate::<Dead>()
            .replicate::<Shielded>()
            .replicate::<Prey>()
            .replicate::<Respawning>()
            .replicate::<KnockedOut>()
            .replicate::<Executing>()
            .replicate::<DamageRecap>()
            .replicate::<AtChest>()
            .replicate::<AtCrafter>()
            .replicate::<AtVault>()
            .replicate::<Gathering>()
            .replicate::<Deposit>()
            .replicate::<Held>()
            .replicate::<Worn>()
            .replicate::<Inventory>()
            .replicate::<Order>()
            .replicate_filtered::<Cooldowns, With<Player>>()
            .replicate_filtered::<Sheet, With<Player>>()
            .replicate::<InCombat>()
            .replicate::<Riding>()
            .replicate::<Calling>()
            .replicate::<Near>()
            .replicate_once::<Parked>()
            .replicate::<Party>()
            .replicate::<Team>()
            .replicate::<Queued>()
            .replicate_once::<Sack>()
            .replicate_once::<GoldPile>()
            .replicate::<AtSack>()
            .replicate::<Gold>()
            .replicate::<Fame>()
            .replicate::<TabList>()
            .replicate::<OpenTab>()
            .add_client_message::<VaultCommand>(Channel::Ordered)
            .replicate_once::<ActiveSpell>()
            // The braziers change.
            .replicate::<Fixture>()
            .replicate_once::<Boss>()
            .replicate::<Using>()
            .replicate::<Arriving>()
            .replicate::<Dungeon>()
            .replicate::<Stragglers>()
            .replicate::<Closing>()
            .replicate::<DungeonChest>()
            .replicate::<Guise>()
            .replicate::<Gaze>()
            .replicate::<Glowing>()
            .replicate::<GuildTag>()
            .replicate::<SiegeSide>()
            .replicate::<Banner>()
            .replicate::<Striking>()
            .replicate::<Claiming>()
            .add_visibility_filter::<Controller>()
            .add_visibility_filter::<FameOwner>()
            .add_visibility_filter::<Spot>()
            .add_visibility_filter::<Veil>()
            .add_visibility_filter::<Buried>()
            .add_visibility_filter::<RecapReader>()
            .add_mapped_client_message::<PlayerCommand>(Channel::Ordered)
            .add_mapped_server_message::<CombatEvent>(Channel::Ordered)
            .add_server_message::<ArenaNews>(Channel::Ordered)
            .add_server_message::<TerritoryNews>(Channel::Ordered)
            .add_client_message::<SocialCommand>(Channel::Ordered)
            .add_server_message::<ChatLine>(Channel::Ordered)
            .add_server_message::<Invitation>(Channel::Ordered)
            .add_server_message::<Roster>(Channel::Ordered)
            .add_server_message::<FriendList>(Channel::Ordered)
            .add_client_message::<crate::mail::MailRequest>(Channel::Ordered)
            .add_server_message::<crate::mail::Mailbox>(Channel::Ordered)
            .add_client_message::<crate::combat::history::HistoryRequest>(Channel::Ordered)
            .add_server_message::<crate::combat::history::History>(Channel::Ordered)
            .add_server_message::<Companions>(Channel::Ordered)
            .add_server_message::<Battle>(Channel::Ordered)
            .add_server_message::<Standings>(Channel::Ordered)
            .add_server_message::<Lobby>(Channel::Ordered)
            .add_client_message::<MarketCommand>(Channel::Ordered)
            .add_server_message::<MarketNews>(Channel::Ordered)
            .add_client_message::<GuildCommand>(Channel::Ordered)
            .add_server_message::<GuildNews>(Channel::Ordered)
            .add_systems(
                FixedPostUpdate,
                increment_tick
                    .in_set(ServerSystems::IncrementTick)
                    .run_if(is_update_step),
            )
            .add_systems(
                PostUpdate,
                (
                    place_things,
                    // Every time, so a new trap never leaves uncovered.
                    bury_traps,
                    address_recaps,
                    veil_characters.run_if(resource_changed::<ServerTick>),
                    tell_events,
                    tell_arena,
                    tell_territory,
                    social::tell_roster,
                    social::tell_friends,
                    battle::tell_battle,
                    battle::tell_lobby,
                    (social::tell_companions, battle::tell_standings)
                        .run_if(on_timer(Duration::from_secs(1))),
                )
                    .chain()
                    .before(ServerSystems::Send)
                    .run_if(in_state(ServerState::Running)),
            )
            .add_systems(
                FixedUpdate,
                (
                    hear_arena,
                    hear_territory,
                    siege::follow_siege,
                    social::hear_people,
                    social::hear_friends,
                    guilds::hear_guild,
                    battle::hear_battle,
                    status::follow_statuses,
                    cast::tick_cooldowns,
                    mana::recover_mana,
                    fight::follow_fights,
                    mounts::follow_calls,
                    gathering::follow_gathering,
                    cast::follow_casts,
                    cast::follow_spells,
                    doors::follow_doors,
                    copies::follow_closing,
                    sack::follow_sacks,
                    follow_clocks,
                )
                    .chain()
                    .run_if(in_state(AppState::Playing))
                    .run_if(resource_exists::<Online>),
            );
    }
}

fn is_update_step(mut step: Local<u32>) -> bool {
    *step = (*step + 1) % STEPS_PER_UPDATE;
    *step == 0
}

/// Decides which clients receive which things.
fn place_things(
    mut commands: Commands,
    moved: Query<
        (Entity, &Position, Option<&Controller>, Option<&Spot>),
        (
            With<Replicated>,
            Or<(Changed<Position>, Changed<Controller>)>,
        ),
    >,
    spells: Query<(Entity, &ActiveSpell), Without<Spot>>,
    views: Query<&View>,
) {
    for (entity, position, controller, spot) in &moved {
        let chunk = chunk_of(position.0);
        let owner = controller
            .and_then(|controller| controller.0)
            .and_then(ClientId::entity);
        let next = Spot { chunk, owner };
        if spot != Some(&next) {
            commands.entity(entity).insert(next);
        }
        if controller.is_some() && spot.is_none_or(|spot| spot.owner != owner) {
            commands.entity(entity).insert(FameOwner(owner));
        }
        if let Some(client) = owner
            && views.get(client).ok() != Some(&View(chunk))
        {
            // The client may have left in the meantime.
            commands.entity(client).try_insert(View(chunk));
        }
    }
    for (entity, spell) in &spells {
        commands.entity(entity).insert(Spot {
            chunk: chunk_of(spell.aim.origin),
            owner: None,
        });
    }
}

/// The recap goes to who plays the character, who may have changed connection.
fn address_recaps(mut commands: Commands, recaps: Query<(Entity, &Controller, &RecapReader)>) {
    for (entity, controller, reader) in &recaps {
        let next = RecapReader(controller.0.and_then(ClientId::entity));
        if *reader != next {
            commands.entity(entity).insert(next);
        }
    }
}

/// Tells the clients only the characters that their player can see. It runs when
/// the state of the world is about to leave: in between nobody appears and
/// nobody disappears, so a veil always says what the clients know.
fn veil_characters(
    mut commands: Commands,
    shaded: Query<(Entity, &Shade, Option<&Veil>)>,
    bare: Query<Entity, (With<Veil>, Without<Shade>)>,
    players: Query<(Entity, &Controller)>,
) {
    for entity in &bare {
        commands.entity(entity).remove::<Veil>();
    }
    for (entity, shade, veil) in &shaded {
        let next = Veil(
            players
                .iter()
                .filter(|(player, _)| shade.is_seen_by(*player))
                .filter_map(|(_, controller)| controller.0.and_then(ClientId::entity))
                .collect(),
        );
        if veil != Some(&next) {
            commands.entity(entity).insert(next);
        }
    }
}

/// Tells a trap only to the clients whose player can notice it.
fn bury_traps(
    mut commands: Commands,
    traps: Query<(Entity, &ActiveSpell, Option<&Buried>)>,
    setters: Query<Allegiance>,
    players: Query<(&Controller, &Position, Allegiance)>,
) {
    for (entity, spell, buried) in &traps {
        let def = spell.spell.runic_def(spell.rune);
        if !matches!(def.trigger, Trigger::FirstEligible { .. }) {
            continue;
        }
        let setter = setters.get(spell.caster).ok().map(Stance::from);
        let next = Buried(
            players
                .iter()
                .filter(|(_, position, stance)| {
                    position.0.distance(spell.aim.point) <= TRAP_SIGHT
                        || setter.is_some_and(|setter| {
                            side_of(setter, Stance::from(*stance)) == Side::Allied
                        })
                })
                .filter_map(|(controller, ..)| controller.0.and_then(ClientId::entity))
                .collect(),
        );
        if buried != Some(&next) {
            commands.entity(entity).insert(next);
        }
    }
}

/// Characters that an event is about.
fn people_of(event: &CombatEvent) -> [Option<Entity>; 2] {
    match *event {
        CombatEvent::Attacked { source, target } => [Some(source), Some(target)],
        CombatEvent::Damaged { source, target, .. } => [source, Some(target)],
        CombatEvent::Released { caster: unit, .. }
        | CombatEvent::Step { caster: unit, .. }
        | CombatEvent::Interrupted { caster: unit, .. }
        | CombatEvent::Burst { caster: unit, .. }
        | CombatEvent::Absorbed { target: unit, .. }
        | CombatEvent::Healed { target: unit, .. }
        | CombatEvent::Restored { target: unit, .. }
        | CombatEvent::Shoved { target: unit }
        | CombatEvent::StatusApplied { target: unit, .. }
        | CombatEvent::Cleansed { target: unit }
        | CombatEvent::Purged { target: unit } => [Some(unit), None],
    }
}

fn tell_events(
    mut events: MessageReader<CombatEvent>,
    tick: Res<ServerTick>,
    positions: Query<&Position>,
    veils: Query<&Veil>,
    clients: Query<(Entity, &View), With<AuthorizedClient>>,
    mut late: Local<Vec<(Entity, CombatEvent)>>,
    mut outbox: MessageWriter<ToClients<CombatEvent>>,
) {
    let is_veiled = |client: Entity, event: &CombatEvent| {
        people_of(event).into_iter().flatten().any(|unit| {
            veils
                .get(unit)
                .is_ok_and(|veil| !veil.is_visible(client, None))
        })
    };
    // Who strikes from the dark appears together with its first blow, but only
    // the next time that the state of the world leaves.
    if tick.is_changed() {
        for (client, event) in late.drain(..) {
            if clients.contains(client) && !is_veiled(client, &event) {
                outbox.write(ToClients {
                    targets: SendTargets::Single(client.into()),
                    message: event,
                });
            }
        }
    }
    let chunk_of_unit = |unit| positions.get(unit).ok().map(|place| chunk_of(place.0));
    for event in events.read() {
        // A client refuses events about characters it does not know, so it must
        // see everything the event talks about.
        let (first, second) = match *event {
            CombatEvent::Step { caster, at, .. } => (Some(chunk_of(at)), chunk_of_unit(caster)),
            CombatEvent::Burst { caster, at, .. } => (Some(chunk_of(at)), chunk_of_unit(caster)),
            CombatEvent::Attacked { source, target }
            | CombatEvent::Damaged {
                source: Some(source),
                target,
                ..
            } => (chunk_of_unit(target), chunk_of_unit(source)),
            CombatEvent::Released { caster: unit, .. }
            | CombatEvent::Interrupted { caster: unit, .. }
            | CombatEvent::Damaged { target: unit, .. }
            | CombatEvent::Absorbed { target: unit, .. }
            | CombatEvent::Healed { target: unit, .. }
            | CombatEvent::Restored { target: unit, .. }
            | CombatEvent::Shoved { target: unit }
            | CombatEvent::StatusApplied { target: unit, .. }
            | CombatEvent::Cleansed { target: unit }
            | CombatEvent::Purged { target: unit } => {
                let chunk = chunk_of_unit(unit);
                (chunk, chunk)
            }
        };
        let (Some(first), Some(second)) = (first, second) else {
            continue;
        };
        for (client, view) in &clients {
            if view.sees(first) && view.sees(second) {
                if is_veiled(client, event) {
                    late.push((client, *event));
                    continue;
                }
                outbox.write(ToClients {
                    targets: SendTargets::Single(client.into()),
                    message: *event,
                });
            }
        }
    }
}

fn tell_arena(
    dragon: Res<DragonState>,
    chest: Res<Chest>,
    newcomers: Query<Entity, Added<AuthorizedClient>>,
    mut last: Local<Option<(crate::actors::dragon::DragonPhase, Chest)>>,
    mut outbox: MessageWriter<ToClients<ArenaNews>>,
) {
    let news = || ArenaNews {
        dragon: *dragon,
        chest: chest.clone(),
    };
    let is_old = last
        .as_ref()
        .is_some_and(|(phase, items)| *phase == dragon.phase && *items == *chest);
    if !is_old {
        *last = Some((dragon.phase, chest.clone()));
        outbox.write(ToClients {
            targets: SendTargets::CLIENTS_ONLY,
            message: news(),
        });
        return;
    }
    for client in &newcomers {
        outbox.write(ToClients {
            targets: SendTargets::Single(client.into()),
            message: news(),
        });
    }
}

fn hear_arena(
    mut inbox: MessageReader<ArenaNews>,
    mut dragon: ResMut<DragonState>,
    mut chest: ResMut<Chest>,
) {
    if let Some(news) = inbox.read().last() {
        *dragon = news.dragon;
        *chest = news.chest.clone();
    }
}

fn tell_territory(
    territory: Res<Territory>,
    newcomers: Query<Entity, Added<AuthorizedClient>>,
    mut last: Local<Option<Territory>>,
    mut outbox: MessageWriter<ToClients<TerritoryNews>>,
) {
    let is_news = last
        .as_ref()
        .is_none_or(|told| territory.is_news_after(told));
    if is_news {
        *last = Some(territory.clone());
        outbox.write(ToClients {
            targets: SendTargets::CLIENTS_ONLY,
            message: TerritoryNews(territory.clone()),
        });
        return;
    }
    for client in &newcomers {
        outbox.write(ToClients {
            targets: SendTargets::Single(client.into()),
            message: TerritoryNews(territory.clone()),
        });
    }
}

/// Keeps the last news, with the walls of the map as those of the host.
fn hear_territory(
    mut inbox: MessageReader<TerritoryNews>,
    mut territory: ResMut<Territory>,
    mut map: ResMut<Map>,
) {
    let Some(TerritoryNews(news)) = inbox.read().last() else {
        return;
    };
    *territory = news.clone();
    if let Some(plot) = map.plot
        && !territory.is_raised(plot, &map)
    {
        territory.raise(plot, &mut map);
    }
}

fn follow_clocks(
    time: Res<Time>,
    mut dragon: ResMut<DragonState>,
    mut respawning: Query<&mut Respawning>,
    mut fallen: Query<&mut KnockedOut>,
    mut finishing: Query<&mut Executing>,
) {
    dragon.since_death += time.delta_secs();
    for mut waiting in &mut respawning {
        waiting.0 = (waiting.0 - time.delta_secs()).max(0.0);
    }
    for mut knocked in &mut fallen {
        let knocked = knocked.bypass_change_detection();
        knocked.left = (knocked.left - time.delta_secs()).max(0.0);
    }
    for mut executing in &mut finishing {
        executing.bypass_change_detection().elapsed += time.delta_secs();
    }
}
