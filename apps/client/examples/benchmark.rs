//! Measures the worst cases of the design. First the rules alone, as on a server:
//! twenty people who fight the dragon while twenty more buy among ten thousand
//! orders. Then frames per second and memory at 1920x1080: the whole world
//! crossed, the dragon with twenty enemies, twenty people in the city, twenty
//! riders and two hundred sacks around a tower of the island.
//! No window is opened, so the refresh rate of the screen does not hide the
//! result.
//!
//! `cargo run --release --example benchmark`

use std::{
    process::Command,
    time::{Duration, Instant},
};

use bevy::{
    app::ScheduleRunnerPlugin,
    audio::AudioPlugin,
    camera::RenderTarget,
    prelude::*,
    render::{
        Render, RenderApp, RenderSystems,
        render_resource::{PollType, TextureFormat},
        renderer::RenderDevice,
    },
    state::app::StatesPlugin,
    time::TimeUpdateStrategy,
    window::{ExitCondition, WindowResolution},
    winit::WinitPlugin,
};
use bevy_replicon::prelude::{ClientId, FromClient};
use drago_client::{
    ClientPlugin, RulesPlugin,
    actors::{
        Actor, ActorKind, Mover, Player, Position,
        dragon::Dragon,
        enemies::Minion,
        player::{NewPlayer, Order},
    },
    combat::{
        cast::{Aim, CastRequest, Cooldowns},
        damage::Health,
        mana::Mana,
        spells::SpellId,
    },
    config::{CITY_RADIUS, MAP_SEED, SACK_TIME, TICKS_PER_SECOND, WORLD_SIZE},
    fame::Fame,
    gold::{Gold, Ledger},
    items::{
        catalog::{ItemId, MarketId, NpcId},
        crafting::AtCrafter,
        inventory::{Inventory, Item},
        sack::Fallen,
    },
    market::{
        MarketCommand,
        book::Side,
        fees::Rate,
        now,
        trade::{Customer, Exchange, Goods},
    },
    mounts::Riding,
    net::Controller,
    online::LocalPlayer,
    state::AppState,
    world::{
        generate::generate,
        grid::{Camp, Map, tile_center, tile_of},
        island::ISLAND,
    },
};

const SIZE: UVec2 = UVec2::new(1920, 1080);
/// Tiles between two stops while crossing the map.
const STRIDE: usize = 24;
/// Frames at each stop.
const STOP: usize = 3;
const WARM_UP: Duration = Duration::from_secs(3);
const MEASURE: Duration = Duration::from_secs(12);
/// Sacks on the ground in the last measure.
const SACKS: usize = 200;
/// Open orders while the rules are measured, and who put them there.
const ORDERS: usize = 10_000;
const SELLERS: usize = 1_000;
/// People who fight, and as many who buy.
const PEOPLE: u64 = 20;
const STEPS: usize = 1_800;

/// Where the measures are taken, in order.
#[derive(Clone, Copy, Default)]
enum Stage {
    #[default]
    Arena,
    City,
    Island,
}

impl Stage {
    /// What is in the middle of the picture, more or less.
    fn center(self, map: &Map) -> Vec2 {
        match self {
            Self::Arena => map.arena.center,
            // Shops on one side, trees and rocks outside the gate on the other.
            Self::City => map.start + Vec2::new(4.0, 0.0),
            Self::Island => ISLAND.center,
        }
    }
}

#[derive(Resource, Default)]
struct Bench {
    frame: usize,
    stage: Stage,
    arrived: Option<Instant>,
    last: Option<Instant>,
    frames: Vec<f32>,
}

/// Half of the orders sell and half ask, for less.
fn full_market() -> Exchange {
    let mut exchange = Exchange::default();
    let mut ledger = Ledger::default();
    let market = MarketId::Market;
    for seller in 0..SELLERS {
        let mut who = Customer {
            id: 1_000 + seller as u64,
            market,
            rate: Rate::of_sales(market),
            inventory: Inventory::empty(),
            gold: Gold(1_000_000),
        };
        for index in 0..ORDERS / SELLERS {
            let materials = [ItemId::LightWood, ItemId::Limestone, ItemId::Copper];
            let kind = materials[(seller + index) % materials.len()];
            let price = 100 + (seller * 7 % 50) as u32;
            let result = if index % 2 == 0 {
                assert!(who.inventory.add(Item::stack(kind, 99)));
                let goods = Goods::Pieces { kind, count: 99 };
                exchange.place_sale(&mut who, goods, price, now(), &mut ledger)
            } else {
                exchange.place_request(&mut who, kind, 99, price - 60, now(), &mut ledger)
            };
            result.expect("the order is accepted");
        }
    }
    exchange
}

/// How long the steps of the rules last while many people fight and buy.
fn measure_rules(map: Map) {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        StatesPlugin,
        RulesPlugin {
            map: map.clone(),
            luck: 1,
        },
    ))
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
        1.0 / TICKS_PER_SECOND,
    )))
    .insert_resource(full_market());
    app.finish();
    app.cleanup();
    app.world_mut()
        .resource_mut::<NextState<AppState>>()
        .set(AppState::Playing);
    for _ in 0..3 {
        app.update();
    }

    let world = app.world_mut();
    let dragon = world
        .query_filtered::<Entity, With<Dragon>>()
        .single(world)
        .expect("the dragon is there");
    let city = map.city.expect("a city");
    let merchant = city.place_of(NpcId::Merchant).expect("a merchant");
    let (mut fighters, mut buyers) = (Vec::new(), Vec::new());
    for id in 1..=PEOPLE * 2 {
        let fights = id <= PEOPLE;
        let client = ClientId::Client(world.spawn_empty().id());
        let way = Vec2::from_angle(id as f32 * std::f32::consts::TAU / PEOPLE as f32);
        let person = NewPlayer {
            player: Player {
                id,
                name: format!("Persona {id}"),
            },
            controller: Controller(Some(client)),
            position: if fights {
                map.arena.center + way * 4.0
            } else {
                merchant.move_towards(map.start, 1.2)
            },
            health: None,
            inventory: Inventory::default(),
            tabs: default(),
            gold: Gold(1_000_000_000),
            fame: Fame::default(),
            lasting: Vec::new(),
        };
        let entity = world.spawn(person.into_bundle()).id();
        if fights {
            world.entity_mut(entity).insert(Order::Attack(dragon));
            fighters.push(entity);
        } else {
            world.entity_mut(entity).insert(AtCrafter(NpcId::Merchant));
            buyers.push((entity, client));
        }
    }
    app.update();

    let mut steps = Vec::with_capacity(STEPS);
    let mut slowest_buying: f32 = 0.0;
    for step in 0..STEPS {
        let world = app.world_mut();
        // Nobody falls, and the bags never fill up.
        for fighter in &fighters {
            world.entity_mut(*fighter).insert(Order::Attack(dragon));
        }
        for entity in fighters.iter().chain([&dragon]) {
            if let Some(mut health) = world.get_mut::<Health>(*entity) {
                health.current = health.max;
            }
        }
        // Everybody buys six times each second.
        let is_buying = step % 10 == 0;
        for (buyer, client_id) in buyers.iter().filter(|_| is_buying) {
            world.entity_mut(*buyer).insert(Inventory::default());
            world.write_message(FromClient {
                client_id: *client_id,
                message: MarketCommand::Buy {
                    kind: ItemId::LightWood,
                    count: 5,
                    most: 1_000,
                },
            });
        }
        let start = Instant::now();
        app.update();
        let spent = start.elapsed().as_secs_f32() * 1000.0;
        steps.push(spent);
        if is_buying {
            slowest_buying = slowest_buying.max(spent);
        }
    }
    let exchange = app.world().resource::<Exchange>();
    let left = exchange.book(MarketId::Market).iter();
    let sales = left.filter(|order| order.side == Side::Sell).count();
    steps.sort_by(f32::total_cmp);
    println!("rules: {PEOPLE} people fight, {PEOPLE} buy, {ORDERS} orders ({sales} left on sale)");
    println!(
        "99% of the steps last less than {:.2} ms, those with a purchase {slowest_buying:.2} ms at most",
        steps[steps.len() * 99 / 100]
    );
}

fn main() -> AppExit {
    measure_rules(generate(MAP_SEED));
    let mut map = generate(MAP_SEED);
    for side in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y] {
        map.camps.push(Camp {
            position: map.arena.center + side * 5.0,
            members: vec![
                ActorKind::Goblin,
                ActorKind::Archer,
                ActorKind::Shaman,
                ActorKind::Goblin,
                ActorKind::Archer,
            ],
        });
    }
    let mut app = App::new();
    app.add_plugins((
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    resolution: WindowResolution::new(SIZE.x, SIZE.y),
                    ..default()
                }),
                exit_condition: ExitCondition::DontExit,
                ..default()
            })
            .set(ImagePlugin::default_nearest())
            .disable::<AudioPlugin>()
            .disable::<WinitPlugin>(),
        ScheduleRunnerPlugin::run_loop(Duration::ZERO),
        RulesPlugin { map, luck: 1 },
        ClientPlugin,
    ))
    .init_resource::<Bench>()
    .add_systems(PostStartup, prepare)
    .add_systems(Last, run);
    // Count the work of the graphics card too, not only its preparation.
    app.sub_app_mut(RenderApp).add_systems(
        Render,
        (|device: Res<RenderDevice>| {
            device
                .poll(PollType::wait_indefinitely())
                .expect("the graphics card answers");
        })
        .after(RenderSystems::Render),
    );
    app.run()
}

fn prepare(
    mut commands: Commands,
    camera: Single<Entity, With<Camera2d>>,
    mut images: ResMut<Assets<Image>>,
    mut state: ResMut<NextState<AppState>>,
) {
    let image = Image::new_target_texture(SIZE.x, SIZE.y, TextureFormat::Rgba8UnormSrgb, None);
    commands.entity(*camera).insert((
        RenderTarget::Image(images.add(image).into()),
        IsDefaultUiCamera,
    ));
    state.set(AppState::Playing);
}

/// The three animals in turn.
fn rider(index: usize) -> Riding {
    let animals = [ItemId::Horse, ItemId::FrostWolf, ItemId::VharokCub];
    let animal = animals[index % animals.len()];
    let mount = animal.def().mount.as_ref().expect("it is a mount");
    Riding {
        animal,
        health: Health::full(mount.health),
    }
}

/// Nineteen people. Each one gathers from a tree or a rock near the city, and
/// who finds none left stands among the shops.
fn fill_city(commands: &mut Commands, map: &Map) {
    let middle = tile_of(map.start);
    let reach = CITY_RADIUS as i32;
    let mut veins = (-reach..=reach)
        .flat_map(|y| (-reach..=reach).map(move |x| middle + IVec2::new(x, y)))
        .filter(|at| map.is_safe(tile_center(*at)) && map.vein(*at).is_some())
        // From the side of the city.
        .filter(|at| map.is_walkable(*at - IVec2::X));
    for id in 1..20 {
        let (position, order) = match veins.next() {
            Some(at) => (tile_center(at - IVec2::X), Order::Gather(at)),
            None => {
                let way = Vec2::from_angle(id as f32 * std::f32::consts::TAU / 19.0);
                (map.start + way * 3.5, Order::None)
            }
        };
        let person = NewPlayer {
            player: Player {
                id,
                name: format!("Persona {id}"),
            },
            controller: Controller(None),
            position,
            health: None,
            inventory: Inventory::default(),
            tabs: default(),
            gold: Gold::default(),
            fame: Fame::default(),
            lasting: Vec::new(),
        };
        commands.spawn(person.into_bundle()).insert(order);
    }
}

/// Around the tower, all on the screen together.
fn leave_sacks(commands: &mut Commands) {
    for index in 0..SACKS {
        let (row, column) = (index / 20, index % 20);
        let angle = column as f32 / 20.0 * std::f32::consts::TAU;
        let fallen = Fallen {
            name: format!("Persona {index}"),
            position: ISLAND.center + Vec2::from_angle(angle) * (4.5 + row as f32 * 0.8),
            gold: 10,
            items: vec![Item::new(ItemId::RunicSabre); 30],
        };
        let pile_at = fallen.position + Vec2::new(0.0, 0.9);
        fallen.put_down(commands, pile_at, SACK_TIME);
    }
}

fn run(
    mut commands: Commands,
    mut bench: ResMut<Bench>,
    map: Res<Map>,
    player: Single<(Entity, &mut Health, &mut Mana, &mut Cooldowns), With<LocalPlayer>>,
    people: Query<Entity, (With<Player>, Without<LocalPlayer>)>,
    minions: Query<&Position, (With<Minion>, Without<Player>)>,
    mut requests: MessageWriter<CastRequest>,
    mut exit: MessageWriter<AppExit>,
) {
    let (entity, mut health, mut mana, mut cooldowns) = player.into_inner();
    health.current = health.max;
    let index = bench.frame / STOP;
    bench.frame += 1;
    let stops = WORLD_SIZE / STRIDE;
    if index < stops * stops {
        let stop = UVec2::new((index % stops) as u32, (index / stops) as u32);
        let position = (stop.as_vec2() + 0.5) * STRIDE as f32;
        commands
            .entity(entity)
            .insert((Position(position), Mover::default()));
        return;
    }
    let now = Instant::now();
    let center = bench.stage.center(&map);
    let Some(arrived) = bench.arrived else {
        commands
            .entity(entity)
            .insert((Position(center + Vec2::new(4.0, 2.5)), Mover::default()));
        bench.arrived = Some(now);
        return;
    };
    if cooldowns.is_ready(SpellId::HolyCircle) {
        cooldowns.clear();
        mana.current = mana.max;
        requests.write(CastRequest {
            caster: entity,
            spell: SpellId::HolyCircle,
            aim: Aim {
                point: center,
                second_point: None,
                unit: None,
            },
        });
    }
    let elapsed = now - arrived;
    if elapsed > WARM_UP
        && let Some(last) = bench.last
    {
        bench.frames.push((now - last).as_secs_f32() * 1000.0);
    }
    bench.last = Some(now);
    if elapsed < WARM_UP + MEASURE {
        return;
    }

    let mut frames = std::mem::take(&mut bench.frames);
    frames.sort_by(f32::total_cmp);
    let average = frames.iter().sum::<f32>() / frames.len() as f32;
    let slow = frames[frames.len() * 99 / 100];
    match bench.stage {
        Stage::Arena => {
            let near = minions
                .iter()
                .filter(|position| position.0.distance(center) < map.arena.radius)
                .count();
            println!("enemies in the arena: {near}, plus the dragon");
        }
        Stage::City => println!("in the city: twenty people, most of them gathering"),
        Stage::Island => println!("on the island: twenty riders and {SACKS} sacks"),
    }
    println!(
        "average frame: {average:.2} ms, {:.0} fps",
        1000.0 / average
    );
    println!("slowest 1%: {slow:.2} ms, {:.0} fps", 1000.0 / slow);
    bench.arrived = None;
    bench.last = None;
    match bench.stage {
        Stage::Arena => {
            bench.stage = Stage::City;
            fill_city(&mut commands, &map);
            return;
        }
        Stage::City => {
            bench.stage = Stage::Island;
            for person in &people {
                commands.entity(person).despawn();
            }
            for index in 0..19 {
                let angle = index as f32 * std::f32::consts::TAU / 19.0;
                let spot = ISLAND.center + Vec2::from_angle(angle) * 3.5;
                commands.spawn((Actor::new(ActorKind::Player, spot), rider(index)));
            }
            commands.entity(entity).insert(rider(19));
            leave_sacks(&mut commands);
            return;
        }
        Stage::Island => {}
    }
    let memory = Command::new("footprint")
        .arg(std::process::id().to_string())
        .output()
        .map(|output| String::from_utf8_lossy(&output.stdout).into_owned())
        .unwrap_or_default();
    for line in memory.lines().filter(|line| line.contains("ootprint")) {
        println!("{}", line.trim());
    }
    exit.write(AppExit::Success);
}
