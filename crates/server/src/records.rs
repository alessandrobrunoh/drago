//! Between the game world and the database. The world never waits: it leaves
//! work in a queue and reads the answers in a later step.

use std::{net::SocketAddr, sync::mpsc, time::Duration};

use bevy::{platform::collections::HashMap, prelude::*, time::common_conditions::on_real_timer};
use drago_rules::{
    actors::{Player, Position},
    battle::ReturnPoint,
    combat::damage::Health,
    items::inventory::Inventory,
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
    Ticket, accounts,
    people::{self, Character, Left, admit, is_present},
    storage::{self, Work},
};

/// Time between two saves of position and health.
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
}

/// Login service and database, on their own threads.
#[derive(Resource)]
pub struct Records {
    work: UnboundedSender<Work>,
    news: UnboundedReceiver<News>,
    /// Characters being read, and who waits for them.
    loading: HashMap<u64, Loading>,
    http: SocketAddr,
    // Dropped last: the threads stop with it.
    _runtime: Runtime,
}

#[derive(Default)]
struct Loading {
    waiting: Vec<oneshot::Sender<Ticket>>,
    /// The character was saved after the request: what arrives is old.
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

    fn save(&mut self, character: Character) {
        if let Some(loading) = self.loading.get_mut(&character.id) {
            loading.is_stale = true;
        }
        self.ask(Work::Save(Box::new(character)));
    }

    fn load(&mut self, id: u64, reply: oneshot::Sender<Ticket>) {
        let is_first = !self.loading.contains_key(&id);
        self.loading.entry(id).or_default().waiting.push(reply);
        if is_first {
            self.ask(Work::Load(id));
        }
    }
}

/// Keeps characters between one visit and the next. Needs [`Records`].
pub struct RecordsPlugin;

impl Plugin for RecordsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                // First the items: it gives a number to the new ones.
                (save_items, save_everybody.run_if(on_real_timer(SAVE_EVERY)))
                    .chain()
                    .before(people::leave),
                (save_left, read_news).chain().after(people::leave),
            ),
        )
        .add_systems(
            Last,
            // Items may have changed in this very step.
            (save_items, save_everybody, close)
                .chain()
                .run_if(on_message::<AppExit>),
        );
    }
}

type Changing = (
    &'static Player,
    &'static Position,
    &'static Health,
    &'static mut Inventory,
    Option<&'static ReturnPoint>,
);

/// Items are saved at every change.
fn save_items(mut records: ResMut<Records>, mut players: Query<Changing, Changed<Inventory>>) {
    for (player, position, health, mut inventory, home) in &mut players {
        // Numbers concern only the database: they are not a change to send.
        let inventory = inventory.bypass_change_detection();
        storage::number_items(inventory);
        records.save(Character::of(player, position, health, inventory, home));
    }
}

type Kept = (
    &'static Player,
    &'static Position,
    &'static Health,
    &'static Inventory,
    Option<&'static ReturnPoint>,
);

fn save_everybody(mut records: ResMut<Records>, players: Query<Kept>) {
    for (player, position, health, inventory, home) in &players {
        records.save(Character::of(player, position, health, inventory, home));
    }
}

fn save_left(mut records: ResMut<Records>, mut left: MessageReader<Left>) {
    for character in left.read() {
        records.save(character.0.clone());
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
        Ok(()) => info!("tutti i personaggi sono salvati"),
        Err(_) => error!("il database non ha risposto: gli ultimi secondi di gioco sono persi"),
    }
}
