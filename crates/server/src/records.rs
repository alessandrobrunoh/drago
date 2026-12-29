//! Between the game world and the database. The world never waits: it leaves
//! work in a queue and reads the answers in a later step.

use std::{net::SocketAddr, sync::mpsc, time::Duration};

use bevy::{platform::collections::HashMap, prelude::*, time::common_conditions::on_real_timer};
use drago_rules::{
    actors::{Player, Position},
    combat::{damage::Health, status::Statuses},
    fame::Fame,
    gold::{Gold, Ledger},
    items::{
        inventory::Inventory,
        sack::{Sack, SackContent},
    },
    market::trade::Exchange,
    siege::{Guilds, Territory, TerritoryChanges},
    state::AppState,
};
use tokio::{
    net::TcpListener,
    runtime::{Builder, Runtime},
    sync::{
        mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel},
        oneshot,
    },
};

use crate::{
    Ticket, accounts, market,
    people::{self, Away, Belongings, Character, Expected, Left, admit, is_present},
    sacks::{self, Numbers},
    storage::{self, Changes, Saved, Work},
};

/// Time between two saves of position, health and Fame, and of the time that the
/// sacks have left.
const SAVE_EVERY: Duration = Duration::from_secs(30);
/// Longest wait for the last saves when the server closes.
const LAST_WAIT: Duration = Duration::from_secs(15);

/// What the world hears from the other threads.
pub enum News {
    /// Someone proved to own a character and waits for a ticket.
    Knock {
        id: u64,
        reply: oneshot::Sender<Ticket>,
    },
    /// Without character when it could not be read.
    Loaded {
        id: u64,
        character: Option<Box<Character>>,
    },
    /// The database refused a save, and writes nothing more.
    Refused,
}

/// Login service and database, on their own threads.
#[derive(Resource)]
pub struct Records {
    work: UnboundedSender<Work>,
    news: UnboundedReceiver<News>,
    /// Characters being read, and who waits for them.
    loading: HashMap<u64, Loading>,
    /// What was on the ground and in the markets, until the world takes it back.
    saved: Option<Saved>,
    http: SocketAddr,
    // Dropped last: the threads stop with it.
    _runtime: Runtime,
}

#[derive(Default)]
struct Loading {
    waiting: Vec<oneshot::Sender<Ticket>>,
    /// The character was saved or paid after the request: what arrives is old.
    is_stale: bool,
}

impl Records {
    /// Connects to the database and starts to answer logins on `listen`.
    pub fn open(database: &str, listen: SocketAddr) -> Result<Self, BevyError> {
        let runtime = Builder::new_multi_thread()
            .worker_threads(2)
            .thread_name("accounts")
            .enable_all()
            .build()?;
        let pool = runtime.block_on(storage::open(database))?;
        let saved = runtime.block_on(storage::load_world(&pool))?;
        let listener = runtime.block_on(TcpListener::bind(listen))?;
        let http = listener.local_addr()?;
        let (work, to_do) = unbounded_channel();
        let (tell, news) = unbounded_channel();
        runtime.spawn(storage::keep(pool.clone(), to_do, tell.clone()));
        runtime.spawn(async move {
            if let Err(problem) = axum::serve(listener, accounts::router(pool, tell)).await {
                error!("il servizio di accesso si è fermato: {problem}");
            }
        });
        Ok(Self {
            work,
            news,
            loading: HashMap::default(),
            saved: Some(saved),
            http,
            _runtime: runtime,
        })
    }

    /// Where logins are answered.
    pub fn http(&self) -> SocketAddr {
        self.http
    }

    fn ask(&self, work: Work) {
        if self.work.send(work).is_err() {
            error!("il database non riceve più lavoro");
        }
    }

    /// What the last run left, only once.
    pub(crate) fn take_saved(&mut self) -> Option<Saved> {
        self.saved.take()
    }

    fn save(&mut self, changes: Changes) {
        if changes.is_empty() {
            return;
        }
        let written = changes.characters.iter().map(|character| character.id);
        let paid = changes.market.credits.iter().map(|(person, _)| *person);
        for id in written.chain(paid) {
            if let Some(loading) = self.loading.get_mut(&id) {
                loading.is_stale = true;
            }
        }
        self.ask(Work::Save(Box::new(changes)));
    }

    fn load(&mut self, id: u64, reply: oneshot::Sender<Ticket>) {
        let is_first = !self.loading.contains_key(&id);
        self.loading.entry(id).or_default().waiting.push(reply);
        if is_first {
            self.ask(Work::Load(id));
        }
    }
}

/// Keeps characters, and what is on the ground, between one visit and the next.
/// Needs [`Records`].
pub struct RecordsPlugin;

impl Plugin for RecordsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Numbers>()
            .add_systems(OnEnter(AppState::Playing), sacks::put_back)
            .add_systems(
                Update,
                (
                    // First what changed: it gives a number to the new items. Who
                    // enters now must already have what they sold.
                    (
                        save_changes,
                        save_everybody.run_if(on_real_timer(SAVE_EVERY)),
                    )
                        .chain()
                        .before(people::welcome),
                    (save_left, read_news).chain().after(people::leave),
                ),
            )
            .add_systems(
                Last,
                // Items may have changed in this very step.
                (mark_territory, save_changes, save_everybody, close)
                    .chain()
                    .run_if(on_message::<AppExit>),
            );
    }
}

type Changing = (
    &'static Player,
    &'static Position,
    &'static Health,
    (
        &'static mut Inventory,
        &'static Gold,
        &'static Fame,
        &'static Statuses,
    ),
    Away<'static>,
);

/// Items and Gold are saved at every change. Fame changes with every fallen
/// enemy: alone it waits for [`save_everybody`], as position and health do. All
/// that changed since the last time goes in one piece: whoever gives, whoever
/// takes and what is in between. So a conquest and the banner that it cost are
/// saved together or not at all.
fn save_changes(
    mut records: ResMut<Records>,
    mut numbers: ResMut<Numbers>,
    mut players: Query<Changing, Or<(Changed<Inventory>, Changed<Gold>)>>,
    mut sacks: Query<(Entity, &Sack, &Position, &mut SackContent), Changed<SackContent>>,
    mut gone: RemovedComponents<Sack>,
    ledger: Res<Ledger>,
    mut exchange: ResMut<Exchange>,
    mut expected: ResMut<Expected>,
    (territory, guilds, mut siege_changes): (Res<Territory>, Res<Guilds>, ResMut<TerritoryChanges>),
) {
    let is_siege_changed = siege_changes.take();
    // Numbers concern only the database: they are not a change to send.
    let characters = players
        .iter_mut()
        .map(|(player, position, health, belongings, away)| {
            let (mut inventory, gold, fame, statuses) = belongings;
            let inventory = inventory.bypass_change_detection();
            storage::number_items(inventory);
            let belongings = (&*inventory, gold, fame, statuses);
            Character::of(player, position, health, belongings, away)
        })
        .collect();
    let sacks = sacks
        .iter_mut()
        .map(|(entity, sack, position, mut content)| {
            let content = content.bypass_change_detection();
            numbers.saved(entity, sack, position, content)
        })
        .collect();
    records.save(Changes {
        characters,
        sacks,
        gone: gone.read().filter_map(|it| numbers.forget(it)).collect(),
        ledger: ledger.is_changed().then_some(*ledger),
        market: market::changes(&mut exchange, &mut expected),
        territory: is_siege_changed.then(|| territory.saved()),
        guilds: is_siege_changed.then(|| guilds.clone()),
        ..default()
    });
}

/// Blows alone are not saved while the server runs: when it closes, what is left
/// of the walls is.
fn mark_territory(records: Res<Records>, mut changes: ResMut<TerritoryChanges>) {
    // Never over what the world has not taken back yet.
    if records.saved.is_none() {
        changes.mark();
    }
}

type Kept = (
    &'static Player,
    &'static Position,
    &'static Health,
    Belongings<'static>,
    Away<'static>,
);

fn save_everybody(
    mut records: ResMut<Records>,
    numbers: Res<Numbers>,
    players: Query<Kept>,
    sacks: Query<(Entity, &SackContent)>,
) {
    let characters = players
        .iter()
        .map(|(player, position, health, belongings, away)| {
            Character::of(player, position, health, belongings, away)
        })
        .collect();
    let clocks = sacks
        .iter()
        .filter_map(|(entity, content)| Some((numbers.find(entity)?, content.left())))
        .collect();
    records.save(Changes {
        characters,
        clocks,
        ..default()
    });
}

fn save_left(mut records: ResMut<Records>, mut left: MessageReader<Left>) {
    for character in left.read() {
        records.save(character.0.clone().into());
    }
}

fn read_news(world: &mut World) {
    while let Ok(news) = world.resource_mut::<Records>().news.try_recv() {
        match news {
            News::Knock { id, reply } => {
                if is_present(world, id) {
                    // What is in the world is newer than what is saved.
                    give_tickets(world, id, None, vec![reply]);
                } else {
                    world.resource_mut::<Records>().load(id, reply);
                }
            }
            News::Loaded { id, character } => {
                let mut records = world.resource_mut::<Records>();
                let Some(loading) = records.loading.get_mut(&id) else {
                    continue;
                };
                if loading.is_stale {
                    loading.is_stale = false;
                    records.ask(Work::Load(id));
                    continue;
                }
                let waiting = records
                    .loading
                    .remove(&id)
                    .map(|loading| loading.waiting)
                    .unwrap_or_default();
                // Without character nobody gets an answer, and the login fails.
                if let Some(character) = character {
                    give_tickets(world, id, Some(*character), waiting);
                }
            }
            // Going on would mean playing with something that cannot be saved.
            News::Refused => {
                error!("il server si ferma: quello che succede non si può più salvare");
                world.write_message(AppExit::error());
            }
        }
    }
}

fn give_tickets(
    world: &mut World,
    id: u64,
    saved: Option<Character>,
    waiting: Vec<oneshot::Sender<Ticket>>,
) {
    for reply in waiting {
        match admit(world, id, saved.clone()) {
            // Who asked may have given up in the meantime.
            Ok(ticket) => drop(reply.send(ticket)),
            Err(problem) => error!("il lasciapassare non è stato scritto: {problem}"),
        }
    }
}

/// Waits for the database after the last saves, only when the server closes.
fn close(records: Res<Records>) {
    let (done, finished) = mpsc::channel();
    records.ask(Work::Finish(done));
    match finished.recv_timeout(LAST_WAIT) {
        Ok(true) => info!("tutto è salvato"),
        Ok(false) => error!("ciò che è successo dopo il salvataggio rifiutato è perso"),
        Err(_) => error!("il database non ha risposto: gli ultimi secondi di gioco sono persi"),
    }
}
