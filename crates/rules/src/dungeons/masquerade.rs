//! The court of the masks: enemies that look like players, and the Faceless, who
//! steals the look, the name and the spells of who fights it.
//!
//! A stolen face is always a copy. Nothing is taken from the player, and nothing
//! breaks when the player leaves.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::{Belongs, Boss, Inside, Slot, Storey, copies};
use crate::{
    GameSet,
    actors::{
        Actor, ActorKind, Facing, Mover, Player, Position,
        enemies::{Called, Fleeting, Minion, Tactics},
    },
    combat::{
        attack::{Arms, AutoAttack},
        cast::{Aim, CastRequest, Casting, Channeling, Cooldowns},
        damage::{Dead, Health, Shielded},
        definition::{AttackDef, Dose},
        spells::{SpellId, StatusId},
        status::{Giver, Statuses},
    },
    items::{
        catalog::ItemId,
        inventory::{Held, Inventory, SpellKey},
    },
    state::AppState,
    world::{
        grid::{Map, tile_of},
        pathfinding::is_line_clear,
        random::Rng,
    },
};

/// Names over the heads of the masks, one for each place of the palace. They
/// must look like those that people choose.
const NAMES: [&str; 24] = [
    "Luna_92",
    "SirGianni",
    "KekkoPvP",
    "Nonna_Pina",
    "Mirtillo",
    "xOmbrax",
    "Brunilde",
    "TizioCaio",
    "Zefiro77",
    "DonPeppe",
    "Arcimago",
    "LaVale",
    "Grimaldo",
    "Pistacchio",
    "NotteFonda",
    "Bea_Trix",
    "Capitan_Ugo",
    "Ginepro",
    "ErMejo",
    "Sibilla",
    "Il_Conte",
    "Ruggine",
    "Marzapane",
    "Fosca",
];

/// Distance between the places of two companions of the same group.
const GROUP: f32 = 6.5;
/// A foe closer than this to a healer brings its companions back.
const THREAT: f32 = 4.0;
/// Distance that those who strike from afar like to keep.
const RESPECT: f32 = 3.5;

/// Seconds of the first part of the fight, before the first theft.
const FIRST_WAIT: f32 = 6.0;
/// Seconds with its own face between two thefts.
const OWN_TIME: f32 = 2.5;
/// Seconds it stares at who it is about to become: the warning.
const STARE_TIME: f32 = 2.0;
/// Seconds it keeps a stolen face.
const FACE_TIME: f32 = 12.0;
/// Below this share of health it steals two faces at a time.
const DESPERATE: f32 = 0.5;
/// A foe farther than this makes it step into a mirror.
const FAR: f32 = 4.5;

/// It looks like a player with this name. What it holds is [`Held`].
#[derive(Component, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Guise(pub String);

/// It is staring at a player, and is about to steal their face.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Gaze(#[entities] pub Entity);

/// Whose face it is.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
struct Likeness(Entity);

/// Where the Faceless is in its round of thefts, and the seconds left there.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
struct Thief {
    stage: Stage,
    left: f32,
    /// Who was robbed last: next time it is somebody else's turn.
    last: Option<Entity>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    /// Its own face, that is none.
    Own,
    Staring(Entity),
    /// The face of this player.
    Wearing(Entity),
    /// It has just lost a face, and everything hurts it more.
    Bare,
}

impl Default for Thief {
    fn default() -> Self {
        Self {
            stage: Stage::Own,
            left: FIRST_WAIT,
            last: None,
        }
    }
}

/// All that is copied from a player.
#[derive(Clone, Debug, PartialEq)]
struct Face {
    name: String,
    weapon: Option<ItemId>,
    attack: Option<AttackDef>,
    spells: Vec<SpellId>,
}

impl Face {
    fn of(player: &Player, inventory: &Inventory) -> Self {
        // The strongest first. The last one is always there, so who carries no
        // weapon does not leave it without anything to do.
        let keys = [
            SpellKey::E,
            SpellKey::W,
            SpellKey::R,
            SpellKey::D,
            SpellKey::F,
            SpellKey::Q,
        ];
        let spells = keys
            .into_iter()
            .filter_map(|key| inventory.spell(key, false))
            // Among enemies it would call nobody.
            .filter(|spell| *spell != SpellId::Taunt)
            .chain([SpellId::MirrorCut])
            .collect();
        let name = if player.name.is_empty() {
            ActorKind::Player.def().name.to_owned()
        } else {
            player.name.clone()
        };
        Self {
            name,
            weapon: inventory.weapon(),
            attack: inventory.attack(false),
            spells,
        }
    }
}

pub(super) fn build(app: &mut App) {
    app.add_systems(
        FixedUpdate,
        (dress, stand_together, steal_faces, fade)
            .chain()
            .after(copies::guard_bosses)
            .in_set(GameSet::World),
    );
}

/// Weapon in the hands of a mask, and distance that it keeps from its foes.
fn outfit(kind: ActorKind) -> Option<(ItemId, f32)> {
    match kind {
        ActorKind::MaskedBlade => Some((ItemId::RunicSabre, 0.0)),
        ActorKind::MaskedGuard => Some((ItemId::RunicFlamberge, 0.0)),
        ActorKind::MaskedArcher => Some((ItemId::RunicRecurve, RESPECT)),
        ActorKind::MaskedMage => Some((ItemId::RunicRod, RESPECT)),
        ActorKind::MaskedHealer => Some((ItemId::RunicCrook, RESPECT)),
        _ => None,
    }
}

/// Gives each mask its weapon and its name: the same place has always the same.
fn dress(mut commands: Commands, newcomers: Query<(Entity, &ActorKind, &Minion), Added<Minion>>) {
    for (entity, &kind, minion) in &newcomers {
        if kind == ActorKind::Faceless {
            commands
                .entity(entity)
                .insert((Thief::default(), Tactics::default(), Held(None)));
            continue;
        }
        let Some((weapon, distance)) = outfit(kind) else {
            continue;
        };
        let mobs = Storey::at(minion.home).map(|storey| storey.layout().mobs);
        let place = mobs.and_then(|mobs| mobs.iter().position(|(_, home)| *home == minion.home));
        let name = NAMES[place.unwrap_or(0) % NAMES.len()];
        let tactics = Tactics {
            distance,
            ..default()
        };
        commands
            .entity(entity)
            .insert((Held(Some(weapon)), Guise(name.to_owned()), tactics));
    }
}

/// A place of a mask, for its companions.
struct Companion {
    slot: Slot,
    home: Vec2,
    position: Vec2,
    is_healer: bool,
    is_fighting: bool,
}

type Masks<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static ActorKind,
        &'static Minion,
        &'static Belongs,
        &'static Position,
        &'static AutoAttack,
        &'static mut Tactics,
    ),
    (Without<Dead>, Without<Thief>, Without<Fleeting>),
>;

/// A group enters a fight together, and its swords and maces come back for the
/// healer when somebody gets there.
fn stand_together(
    mut masks: Masks,
    players: Query<&Position, (With<Player>, With<Inside>, Without<Dead>)>,
) {
    let companions: Vec<Companion> = masks
        .iter()
        .map(|(_, kind, minion, belongs, position, auto, _)| Companion {
            slot: belongs.0,
            home: minion.home,
            position: position.0,
            is_healer: *kind == ActorKind::MaskedHealer,
            is_fighting: auto.target.is_some(),
        })
        .collect();
    for (_, kind, minion, belongs, _, _, mut tactics) in &mut masks {
        let group = || {
            companions.iter().filter(|other| {
                other.slot == belongs.0 && other.home.distance(minion.home) <= GROUP
            })
        };
        let is_alarmed = group().any(|other| other.is_fighting && other.home != minion.home);
        let is_guard = matches!(kind, ActorKind::MaskedBlade | ActorKind::MaskedGuard);
        let ward = group()
            .find(|other| {
                other.is_healer
                    && players
                        .iter()
                        .any(|player| player.0.distance(other.position) <= THREAT)
            })
            .map(|healer| healer.position)
            .filter(|_| is_guard);
        if tactics.is_alarmed != is_alarmed || tactics.ward != ward {
            tactics.is_alarmed = is_alarmed;
            tactics.ward = ward;
        }
    }
}

type Thieves<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static ActorKind,
        &'static Boss,
        &'static Position,
        &'static Health,
        &'static Cooldowns,
        (Has<Casting>, Has<Channeling>, Has<Shielded>, Has<Dead>),
        &'static mut Thief,
        &'static mut Tactics,
        &'static mut Statuses,
        &'static mut Held,
        &'static mut Arms,
        &'static mut AutoAttack,
        &'static mut Mover,
        &'static mut Facing,
    ),
    Without<Player>,
>;

type People<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Player,
        &'static Inventory,
        &'static Inside,
        &'static Position,
        Has<Dead>,
        Has<Shielded>,
    ),
>;

/// The round of the Faceless: its own face, the stare, a stolen face, and a
/// moment of weakness.
fn steal_faces(
    mut commands: Commands,
    time: Res<Time>,
    map: Res<Map>,
    mut rng: ResMut<Rng>,
    mut thieves: Thieves,
    people: People,
    copies: Query<(Entity, &Belongs), With<Fleeting>>,
    mut requests: MessageWriter<CastRequest>,
) {
    for (
        entity,
        kind,
        boss,
        position,
        health,
        cooldowns,
        (is_casting, is_channeling, is_shielded, is_dead),
        mut thief,
        mut tactics,
        mut statuses,
        mut held,
        mut arms,
        mut auto,
        mut mover,
        mut facing,
    ) in &mut thieves
    {
        let mut unmask = || {
            commands.entity(entity).remove::<(Guise, Gaze)>();
            held.set_if_neq(Held(None));
            arms.set_if_neq(Arms(kind.def().attack));
            tactics.set_if_neq(Tactics::default());
        };
        // Alone again, or dead: everything goes back as it was.
        if is_shielded || is_dead {
            if *thief != Thief::default() {
                unmask();
                *thief = Thief::default();
                for (copy, _) in copies.iter().filter(|(_, owner)| owner.0 == boss.slot) {
                    commands.entity(copy).despawn();
                }
            }
            continue;
        }
        let is_here = |who: Entity| {
            people
                .get(who)
                .is_ok_and(|(_, _, _, inside, ..)| inside.slot == boss.slot)
        };
        let foes: Vec<(Entity, Vec2)> = people
            .iter()
            .filter(|(_, _, _, inside, at, is_dead, is_shielded)| {
                inside.slot == boss.slot
                    && !is_dead
                    && !is_shielded
                    && at.0.distance(boss.home) <= boss.arena
            })
            .map(|(foe, _, _, _, at, ..)| (foe, at.0))
            .collect();
        thief.left -= time.delta_secs();
        let is_over = thief.left <= 0.0;
        let is_acting = is_casting || is_channeling;
        let stage = thief.stage;
        match stage {
            Stage::Own | Stage::Bare => {
                if is_over && stage == Stage::Bare {
                    thief.stage = Stage::Own;
                    thief.left = OWN_TIME;
                } else if is_over && !is_acting {
                    let Some(target) = choose(&foes, thief.last, &mut rng) else {
                        thief.left = OWN_TIME;
                        continue;
                    };
                    *thief = Thief {
                        stage: Stage::Staring(target),
                        left: STARE_TIME,
                        last: Some(target),
                    };
                    // The client warns who is stared at.
                    commands.entity(entity).insert(Gaze(target));
                    tactics.is_busy = true;
                    auto.target = None;
                    mover.stop();
                } else if !is_acting
                    && cooldowns.is_ready(SpellId::MirrorStep)
                    && let Some(&(_, at)) = foes.iter().min_by(|a, b| {
                        let gap = |foe: &(Entity, Vec2)| foe.1.distance_squared(position.0);
                        gap(a).total_cmp(&gap(b))
                    })
                    && at.distance(position.0) > FAR
                {
                    requests.write(CastRequest {
                        caster: entity,
                        spell: SpellId::MirrorStep,
                        aim: Aim {
                            point: at,
                            second_point: None,
                            unit: None,
                        },
                    });
                }
            }
            Stage::Staring(target) => {
                let seen = people
                    .get(target)
                    .ok()
                    .filter(|_| foes.iter().any(|(foe, _)| *foe == target));
                let Some((_, player, inventory, _, at, ..)) = seen else {
                    // Out of its sight before the end: there is nothing to steal.
                    unmask();
                    thief.stage = Stage::Own;
                    thief.left = OWN_TIME;
                    continue;
                };
                if let Some(way) = (at.0 - position.0).try_normalize() {
                    facing.set_if_neq(Facing(way));
                }
                if !is_over {
                    continue;
                }
                let face = Face::of(player, inventory);
                commands
                    .entity(entity)
                    .remove::<Gaze>()
                    .insert((Guise(face.name), Cooldowns::default()));
                held.set_if_neq(Held(face.weapon));
                arms.set_if_neq(Arms(face.attack.or(kind.def().attack)));
                tactics.set_if_neq(Tactics {
                    spells: Some(face.spells),
                    ..default()
                });
                thief.stage = Stage::Wearing(target);
                thief.left = FACE_TIME;
                if health.fraction() <= DESPERATE
                    && let Some(other) = choose(&foes, Some(target), &mut rng)
                    && let Ok((_, player, inventory, ..)) = people.get(other)
                {
                    let face = Face::of(player, inventory);
                    let spot = spot_near(&map, position.0);
                    reflect(&mut commands, boss, other, face, spot);
                }
            }
            Stage::Wearing(of) => {
                if (is_over && !is_acting) || !is_here(of) {
                    unmask();
                    let def = StatusId::Unmasked.def();
                    let giver = Giver {
                        author: entity,
                        cast: 0,
                        damage: 1.0,
                        healing: 1.0,
                    };
                    statuses.apply(Dose::new(def), giver);
                    thief.stage = Stage::Bare;
                    thief.left = def.duration;
                }
            }
        }
    }
}

/// Somebody at random, but not who was chosen last if there is anybody else.
fn choose(foes: &[(Entity, Vec2)], last: Option<Entity>, rng: &mut Rng) -> Option<Entity> {
    let others: Vec<Entity> = foes
        .iter()
        .map(|(foe, _)| *foe)
        .filter(|foe| Some(*foe) != last)
        .collect();
    if others.is_empty() {
        foes.first().map(|(foe, _)| *foe)
    } else {
        Some(rng.pick(&others))
    }
}

/// A free place next to another, or that one.
fn spot_near(map: &Map, from: Vec2) -> Vec2 {
    const STEP: f32 = 1.8;
    (0..8)
        .map(|index| from + Vec2::from_angle(index as f32 * 0.785) * STEP)
        .find(|spot| map.is_walkable(tile_of(*spot)) && is_line_clear(map, from, *spot))
        .unwrap_or(from)
}

/// The second face: a weak copy with a will of its own, for a short time.
fn reflect(commands: &mut Commands, boss: &Boss, of: Entity, face: Face, spot: Vec2) {
    let kind = ActorKind::Reflection;
    commands
        .spawn((
            Actor::new(kind, spot),
            Minion::new(None, boss.home),
            Belongs(boss.slot),
            Called,
            Fleeting(FACE_TIME),
            Likeness(of),
            Guise(face.name),
            Held(face.weapon),
            Tactics {
                spells: Some(face.spells),
                is_alarmed: true,
                ..default()
            },
            DespawnOnExit(AppState::Playing),
        ))
        .insert(Arms(face.attack.or(kind.def().attack)));
}

/// Copies go away after a while, or together with who they look like.
fn fade(
    mut commands: Commands,
    time: Res<Time>,
    mut copies: Query<(Entity, &mut Fleeting, &Likeness, &Belongs), Without<Dead>>,
    people: Query<&Inside, With<Player>>,
) {
    for (entity, mut fleeting, likeness, belongs) in &mut copies {
        fleeting.0 -= time.delta_secs();
        let is_here = people
            .get(likeness.0)
            .is_ok_and(|inside| inside.slot == belongs.0);
        if fleeting.0 <= 0.0 || !is_here {
            // The boss may have taken it away in this same step.
            commands.entity(entity).try_despawn();
        }
    }
}
