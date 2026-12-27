//! A server, some people connected to it and a slow line between them, all in
//! the same test and with real time.

use std::{
    collections::{HashMap, VecDeque},
    net::{Ipv4Addr, SocketAddr, UdpSocket},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

use bevy::{prelude::*, state::app::StatesPlugin};
use drago_client::{
    RulesPlugin, SoloPlugin,
    actors::{Mover, Player, Position, player::PlayerCommand},
    battle::{Battle, Lobby, Phase},
    config::{CITY_RADIUS, TICKS_PER_SECOND},
    fame::Fame,
    gold::Gold,
    items::{catalog::Source, inventory::Inventory},
    market::{
        MarketCommand, MarketNews, MarketPage,
        trade::{Receipt, Refusal},
    },
    online::{LocalPlayer, OnlinePlugin, connect},
    social::{Channel, ChatLine, SocialCommand},
    world::grid::{Arena, Map, tile_center, tile_of},
};
use drago_server::{
    GameServerPlugin,
    door::{Address, Door},
    people::{Character, admit},
};

pub const START: Vec2 = Vec2::new(100.5, 100.5);
pub const ARENA: Arena = Arena {
    center: Vec2::new(300.5, 300.5),
    radius: 14.0,
    chest: Vec2::new(310.5, 300.5),
    exits: [Vec2::new(285.5, 300.5), Vec2::new(315.5, 300.5)],
};
const PATIENCE: Duration = Duration::from_secs(30);

/// What makes a map: the server and every person build the same one.
type MakeMap = fn(Vec2, Arena) -> Map;

fn rules(map: MakeMap) -> App {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        StatesPlugin,
        RulesPlugin {
            map: map(START, ARENA),
            luck: 1,
        },
    ));
    app
}

fn begin(app: &mut App) {
    app.finish();
    app.cleanup();
    app.update();
}

/// Everything a person could read in the chat.
#[derive(Resource, Default)]
struct Heard(Vec<ChatLine>);

fn listen(mut lines: MessageReader<ChatLine>, mut heard: ResMut<Heard>) {
    heard.0.extend(lines.read().cloned());
}

/// Everything that the markets showed or answered.
#[derive(Resource, Default)]
struct Shown(Vec<MarketPage>);

fn look(mut news: MessageReader<MarketNews>, mut shown: ResMut<Shown>) {
    shown.0.extend(news.read().map(|news| news.page.clone()));
}

/// The program of someone playing, without window and drawing.
pub struct Person(pub App);

impl Person {
    /// On the starting screen.
    pub fn new() -> Self {
        Self::on(Map::open)
    }

    fn on(map: MakeMap) -> Self {
        let mut app = rules(map);
        app.add_plugins((SoloPlugin, OnlinePlugin))
            .init_resource::<Heard>()
            .init_resource::<Shown>()
            .add_systems(Update, (listen, look));
        begin(&mut app);
        Self(app)
    }

    pub fn with(ticket: drago_server::Ticket) -> Self {
        Self::new().connected(ticket)
    }

    fn connected(mut self, ticket: drago_server::Ticket) -> Self {
        connect(self.0.world_mut(), ticket).expect("the ticket can be used");
        self
    }

    /// Number of the character in the world.
    pub fn own_id(&mut self) -> u64 {
        let me = self.me().expect("in the world");
        self.get::<Player>(me).expect("a player").id
    }

    pub fn order(&mut self, command: PlayerCommand) {
        self.0.world_mut().write_message(command);
    }

    pub fn ask(&mut self, command: SocialCommand) {
        self.0.world_mut().write_message(command);
    }

    pub fn trade(&mut self, command: MarketCommand) {
        self.0.world_mut().write_message(command);
    }

    /// What the markets sent, from the first page.
    pub fn pages(&self) -> &[MarketPage] {
        &self.0.world().resource::<Shown>().0
    }

    /// How the requests to the markets went, from the first one.
    pub fn answers(&self) -> Vec<Result<Receipt, Refusal>> {
        let answers = self.pages().iter().filter_map(|page| match page {
            MarketPage::Answer(answer) => Some(*answer),
            _ => None,
        });
        answers.collect()
    }

    pub fn trade(&mut self, command: MarketCommand) {
        self.0.world_mut().write_message(command);
    }

    /// What the markets sent, from the first page.
    pub fn pages(&self) -> &[MarketPage] {
        &self.0.world().resource::<Shown>().0
    }

    /// How the requests to the markets went, from the first one.
    pub fn answers(&self) -> Vec<Result<Receipt, Refusal>> {
        let answers = self.pages().iter().filter_map(|page| match page {
            MarketPage::Answer(answer) => Some(*answer),
            _ => None,
        });
        answers.collect()
    }

    pub fn say(&mut self, channel: Channel, text: &str) {
        let text = text.to_owned();
        self.ask(SocialCommand::Say { channel, text });
    }

    /// How many lines of the chat contain a text.
    pub fn heard(&self, text: &str) -> usize {
        let heard = &self.0.world().resource::<Heard>().0;
        heard.iter().filter(|line| line.text.contains(text)).count()
    }

    pub fn me(&mut self) -> Option<Entity> {
        let world = self.0.world_mut();
        world
            .query_filtered::<Entity, With<LocalPlayer>>()
            .iter(world)
            .next()
    }

    /// The local copy of a player, if it can be seen.
    pub fn player(&mut self, id: u64) -> Option<Entity> {
        find(&mut self.0, id)
    }

    pub fn position(&mut self, id: u64) -> Option<Vec2> {
        let player = self.player(id)?;
        self.0.world().get::<Position>(player).map(|it| it.0)
    }

    pub fn get<T: Component>(&self, entity: Entity) -> Option<&T> {
        self.0.world().get::<T>(entity)
    }

    pub fn only<T: Component>(&mut self) -> Option<Entity> {
        only::<T>(&mut self.0)
    }
}

pub fn find(app: &mut App, id: u64) -> Option<Entity> {
    let world = app.world_mut();
    world
        .query::<(Entity, &Player)>()
        .iter(world)
        .find(|(_, player)| player.id == id)
        .map(|(entity, _)| entity)
}

pub fn only<T: Component>(app: &mut App) -> Option<Entity> {
    let world = app.world_mut();
    let mut query = world.query_filtered::<Entity, With<T>>();
    query.single(world).ok()
}

pub struct Network {
    pub server: App,
    pub people: Vec<Person>,
    line: Option<SlowLine>,
    map: MakeMap,
}

impl Network {
    /// Without a city: people can fight where they start.
    pub fn new() -> Self {
        Self::with(|_| {})
    }

    /// With the city around the start.
    pub fn in_city() -> Self {
        Self::in_city_with(|_| {})
    }

    pub fn in_city_with(prepare: impl FnOnce(&mut App)) -> Self {
        Self::open(Map::open_with_city, None, prepare)
    }

    /// Somebody on the starting screen, with the same world of the server.
    pub fn newcomer(&self) -> Person {
        Person::on(self.map)
    }

    /// Every packet takes this long to arrive.
    pub fn with_delay(delay: Duration) -> Self {
        Self::open(Map::open, Some(SlowLine::new(delay)), |_| {})
    }

    /// Adds something to the server before it starts.
    pub fn with(prepare: impl FnOnce(&mut App)) -> Self {
        Self::open(Map::open, None, prepare)
    }

    fn open(map: MakeMap, line: Option<SlowLine>, prepare: impl FnOnce(&mut App)) -> Self {
        let mut server = rules(map);
        server.add_plugins(GameServerPlugin {
            address: Address {
                listen: SocketAddr::from((Ipv4Addr::LOCALHOST, 0)),
                public: line.as_ref().map(|line| line.address),
                most_players: 24,
            },
        });
        prepare(&mut server);
        begin(&mut server);
        let mut network = Self {
            server,
            people: Vec::new(),
            line,
            map,
        };
        let listen = network.server.world().resource::<Door>().listen();
        if let Some(line) = &mut network.line {
            line.start(listen);
        }
        network
    }

    /// Somebody new enters with a new character.
    pub fn join(&mut self, id: u64, position: Vec2) -> usize {
        let character = Character {
            id,
            name: format!("Giocatore {id}"),
            position: Some(position),
            health: None,
            inventory: Inventory::default(),
            gold: Gold::default(),
            fame: Fame::default(),
            lasting: Vec::new(),
        };
        let ticket = admit(self.server.world_mut(), id, Some(character)).expect("a ticket");
        self.people.push(Person::on(self.map).connected(ticket));
        let index = self.people.len() - 1;
        self.until("the person enters", |net| net.people[index].me().is_some());
        index
    }

    pub fn step(&mut self) {
        let start = Instant::now();
        self.server.update();
        for person in &mut self.people {
            person.0.update();
        }
        let step = Duration::from_secs_f64(1.0 / TICKS_PER_SECOND);
        thread::sleep(step.saturating_sub(start.elapsed()));
    }

    pub fn seconds(&mut self, seconds: f32) {
        let end = Instant::now() + Duration::from_secs_f32(seconds);
        while Instant::now() < end {
            self.step();
        }
    }

    /// Goes on until something happens, and says how long it took.
    pub fn until(&mut self, what: &str, mut happened: impl FnMut(&mut Self) -> bool) -> Duration {
        let start = Instant::now();
        while !happened(self) {
            assert!(start.elapsed() < PATIENCE, "never happened: {what}");
            self.step();
        }
        start.elapsed()
    }

    /// Everybody asks for a battle, which starts without the usual wait.
    pub fn battle(&mut self) {
        for person in &mut self.people {
            person.ask(SocialCommand::JoinBattle);
        }
        let people = self.people.len();
        self.until("everybody sees who is in the room", |net| {
            net.people
                .iter()
                .all(|person| person.0.world().resource::<Lobby>().0.len() == people)
        });
        for person in &mut self.people {
            person.ask(SocialCommand::GetReady { is_ready: true });
        }
        self.until("everybody is ready", |net| {
            net.server.world().resource::<Battle>().phase == Phase::Starting
        });
        self.server.world_mut().resource_mut::<Battle>().clock = 0.0;
        self.until("the battle starts on every screen", |net| {
            net.people.iter().all(|person| {
                let battle = person.0.world().resource::<Battle>();
                battle.phase == Phase::Fighting
            })
        });
    }

    /// Moves a character without walking.
    pub fn place(&mut self, id: u64, position: Vec2) {
        let player = find(&mut self.server, id).expect("the player is in the world");
        self.server
            .world_mut()
            .entity_mut(player)
            .insert((Position(position), Mover::default()));
    }

    /// Where to gather in the city, each tile with a free place next to it.
    pub fn veins(&self, source: Source) -> Vec<(IVec2, Vec2)> {
        let map = self.server.world().resource::<Map>();
        let start = tile_of(START);
        let reach = CITY_RADIUS as i32;
        (-reach..=reach)
            .flat_map(|x| (-reach..=reach).map(move |y| start + IVec2::new(x, y)))
            .filter(|at| map.vein(*at).is_some_and(|vein| vein.source == source))
            .map(|at| (at, tile_center(at - IVec2::X)))
            .collect()
    }

    pub fn on_server<T: Component + Clone>(&mut self, id: u64) -> Option<T> {
        let player = find(&mut self.server, id)?;
        self.server.world().get::<T>(player).cloned()
    }
}

/// Holds every packet for a while, like a long distance.
struct SlowLine {
    address: SocketAddr,
    socket: Option<UdpSocket>,
    delay: Duration,
    is_over: Arc<AtomicBool>,
}

impl SlowLine {
    fn new(delay: Duration) -> Self {
        let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).expect("a free port");
        Self {
            address: socket.local_addr().expect("the socket is open"),
            socket: Some(socket),
            delay,
            is_over: Arc::default(),
        }
    }

    fn start(&mut self, server: SocketAddr) {
        let front = self.socket.take().expect("started once");
        let (delay, is_over) = (self.delay, self.is_over.clone());
        thread::spawn(move || carry(&front, server, delay, &is_over));
    }
}

impl Drop for SlowLine {
    fn drop(&mut self) {
        self.is_over.store(true, Ordering::Relaxed);
    }
}

fn carry(front: &UdpSocket, server: SocketAddr, delay: Duration, is_over: &AtomicBool) {
    /// Packets waiting, with the person they come from or go to.
    type Queue = VecDeque<(Instant, SocketAddr, Vec<u8>)>;

    front.set_nonblocking(true).expect("a socket option");
    let mut backs: HashMap<SocketAddr, UdpSocket> = HashMap::new();
    let (mut to_server, mut to_people) = (Queue::new(), Queue::new());
    let mut buffer = [0; 2048];
    while !is_over.load(Ordering::Relaxed) {
        let due = Instant::now() + delay;
        while let Ok((length, person)) = front.recv_from(&mut buffer) {
            to_server.push_back((due, person, buffer[..length].to_vec()));
        }
        for (person, back) in &backs {
            while let Ok(length) = back.recv(&mut buffer) {
                to_people.push_back((due, *person, buffer[..length].to_vec()));
            }
        }
        while to_server.front().is_some_and(|it| it.0 <= Instant::now()) {
            let (_, person, packet) = to_server.pop_front().expect("just seen");
            let back = backs.entry(person).or_insert_with(|| {
                let back = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).expect("a free port");
                back.connect(server).expect("an address on this computer");
                back.set_nonblocking(true).expect("a socket option");
                back
            });
            // Lost packets are part of the life of a network.
            let _ = back.send(&packet);
        }
        while to_people.front().is_some_and(|it| it.0 <= Instant::now()) {
            let (_, person, packet) = to_people.pop_front().expect("just seen");
            let _ = front.send_to(&packet, person);
        }
        thread::sleep(Duration::from_millis(1));
    }
}
