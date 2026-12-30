//! Sets up a battle and moves it on: the same in a window, in the pictures and
//! when only the numbers are wanted.

use bevy::prelude::*;
use bevy_replicon::prelude::ClientId;
use drago_rules::{
    GameSet, battle::Team, combat::cast::ActiveSpell, items::catalog::ItemId, state::AppState,
    world::random::Rng,
};

use crate::{
    army::{self, Army, Mind},
    brain,
    caller::{self, Squad},
    field::Field,
    roster::{self, PARTY, ROLES, Role},
    tally::{self, Tally},
};

/// Seconds in which the two armies only look at each other.
pub const LINEUP: f32 = 6.0;
/// Tiles from the middle to each front at the start.
const START: f32 = 9.5;
/// Tiles between the middles of two squads.
const LANE: f32 = 9.3;
/// Tiles of each line behind the front, and between two of it, by rank.
const RANKS: [(f32, f32); ROLES] = [(0.0, 2.2), (1.6, 1.7), (4.5, 2.0), (5.8, 2.2), (7.2, 2.2)];

/// Who a person plays: it takes the place of an Azzurro with the same role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hero {
    pub role: Role,
    pub weapon: ItemId,
}

/// The battle that is being fought.
#[derive(Resource, Clone, Copy, Debug)]
pub struct Clash {
    /// Fighters of each side.
    pub size: usize,
    pub seed: u64,
    /// Seconds since the armies took their places.
    pub clock: f32,
    pub step: u64,
    pub lineup: f32,
    /// Whether the fighters carry the defences of the engages. Without them the
    /// same seeds give the battles to compare with.
    pub has_defences: bool,
    /// Moved by somebody else from the start.
    pub hero: Option<Hero>,
}

impl Clash {
    pub fn new(size: usize, seed: u64) -> Self {
        Self {
            size,
            seed,
            clock: 0.0,
            step: 0,
            lineup: LINEUP,
            has_defences: true,
            hero: None,
        }
    }

    /// Another battle with the same choices.
    pub fn again(&self, size: usize, seed: u64) -> Self {
        Self {
            has_defences: self.has_defences,
            hero: self.hero,
            ..Self::new(size, seed)
        }
    }
}

pub struct BattlePlugin;

impl Plugin for BattlePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Army>()
            .init_resource::<Tally>()
            .add_systems(
                FixedUpdate,
                (
                    (tick, army::observe, caller::command, brain::think)
                        .chain()
                        .before(GameSet::World),
                    tally::record.in_set(GameSet::Loot),
                )
                    .run_if(in_state(AppState::Playing))
                    .run_if(resource_exists::<Clash>),
            );
    }
}

fn tick(mut clash: ResMut<Clash>) {
    clash.step += 1;
    clash.clock = clash.step as f32 / 60.0;
}

/// Removes the armies and what they left on the ground.
pub fn clear(world: &mut World) {
    let army = world.remove_resource::<Army>().unwrap_or_default();
    for mind in army.minds {
        // Who gave its place to a person may already be gone.
        if world.get_entity(mind.entity).is_ok() {
            world.despawn(mind.entity);
        }
        if let ClientId::Client(connection) = mind.client {
            world.despawn(connection);
        }
    }
    let spells: Vec<Entity> = world
        .query_filtered::<Entity, With<ActiveSpell>>()
        .iter(world)
        .collect();
    for spell in spells {
        world.despawn(spell);
    }
    world.insert_resource(Army::default());
    world.insert_resource(Tally::default());
}

/// Two armies of the same parties, facing each other out of reach.
pub fn set_up(world: &mut World, clash: Clash) {
    world.insert_resource(clash);
    world.insert_resource(Rng::new(clash.seed));
    let field = *world.resource::<Field>();
    let parties = roster::parties(clash.size, clash.has_defences);
    let count = match clash.size {
        0..=20 => 1,
        21..=50 => 3,
        _ => 5,
    };
    let mut army = Army {
        flank_at: [25.0, 25.0],
        // Each side engages first in one seed out of two.
        turn: Some(if clash.seed % 2 == 1 {
            Team::Blue
        } else {
            Team::Red
        }),
        ..default()
    };
    // Five squads stand closer, to stay all on the screen.
    let apart = if count > 3 { LANE - 1.4 } else { LANE };
    let lane = |squad: usize| (squad as f32 - (count as f32 - 1.0) / 2.0) * apart;
    for squad in 0..count {
        for side in Team::ALL {
            let dance = squad as f32 * 0.37;
            army.squads
                .push(Squad::new(side, lane(squad), -START, dance));
        }
    }
    // Each fighter with its squad, in the order of the parties.
    let mut places: Vec<(usize, usize, usize)> = Vec::new();
    for party in 0..parties.len() {
        for member in 0..PARTY {
            places.push((party % count, party, member));
        }
    }
    let rank_of = |&(_, party, member): &(usize, usize, usize)| parties[party][member].rank();
    // The first Azzurro with the role of who plays leaves them the place.
    let mut hero = clash.hero;
    let spots: Vec<(f32, f32)> = places
        .iter()
        .enumerate()
        .map(|(at, place)| {
            let rank = rank_of(place);
            let (depth, spacing) = RANKS[rank];
            let same =
                |other: &&(usize, usize, usize)| other.0 == place.0 && rank_of(other) == rank;
            let index = places[..at].iter().filter(same).count();
            let total = places.iter().filter(same).count();
            let across = (index as f32 - (total as f32 - 1.0) / 2.0) * spacing;
            (depth, across)
        })
        .collect();
    for (at, &(squad, party, member)) in places.iter().enumerate() {
        let usual = parties[party][member];
        let played = hero.take_if(|hero| hero.role == usual.role);
        let (depth, across) = spots[at];
        // Nobody stands exactly in line.
        let mut rng = world.resource_mut::<Rng>();
        let jitter = Vec2::new(rng.unit() - 0.5, rng.unit() - 0.5) * 0.35;
        let (depth, across) = (depth + jitter.x, across + jitter.y);
        let mut sides = Team::ALL;
        // In turn one side and the other enter the world first.
        if at % 2 == 1 {
            sides.reverse();
        }
        let mut minds = [None; 2];
        for side in sides {
            let index = at * 2 + side as usize;
            let client = ClientId::Client(world.spawn_empty().id());
            let spot = field.at(side, -START - depth, lane(squad) + across);
            let played = played.filter(|_| side == Team::Blue);
            let build = played.map_or(usual, |hero| roster::chosen(hero.role, hero.weapon));
            let person = build.person(index as u64 + 1, client, spot);
            let number = (party * 2 + side as usize) as u32 + 1;
            let entity = roster::spawn(world, person, side, number);
            minds[side as usize] = Some(Mind {
                entity,
                client,
                side,
                party: number,
                squad: squad * 2 + side as usize,
                build,
                depth,
                across,
                evasion: None,
                flank: None,
                is_played: played.is_some(),
                answers: 0,
            });
        }
        for mind in minds.into_iter().flatten() {
            army.squads[mind.squad].members.push(army.minds.len());
            army.minds.push(mind);
        }
    }
    let tally = Tally {
        stats: vec![default(); army.minds.len()],
        ..default()
    };
    world.insert_resource(army);
    world.insert_resource(tally);
}
