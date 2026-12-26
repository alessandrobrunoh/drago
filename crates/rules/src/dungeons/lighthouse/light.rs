//! What shines in the lighthouse, and who can be seen. The light goes through
//! the walls, as it does on the screen.

use bevy::{ecs::system::SystemParam, platform::collections::HashSet, prelude::*};
use drago_content::DungeonId;
use serde::{Deserialize, Serialize};

use super::super::{Fixture, Slot};
use crate::{
    actors::{ActorKind, Mover, Player, Position, player::Order},
    combat::{
        attack::AutoAttack,
        cast::{ActiveSpell, Casting, Channeling, CombatEvent},
        damage::Dead,
    },
    social::Party,
};

/// Tiles around a lit brazier in which everybody is seen.
pub const BRAZIER_LIGHT: f32 = 6.0;
/// The same around who fights or casts a spell.
pub const GLOW: f32 = 2.0;
/// The same around a spell at work.
pub const SPELL_LIGHT: f32 = 2.5;
/// Distance at which a character is seen even in the dark.
pub const NEAR: f32 = 2.5;
/// Seconds for which who has fought is still seen.
const GLOW_TIME: f32 = 1.5;

/// Whether a place is in the lighthouse, where one sees only by the light.
pub fn is_dark(position: Vec2) -> bool {
    Slot::at(position).is_some_and(|slot| slot.dungeon() == DungeonId::Lighthouse)
}

/// The character has just cast, given or taken a blow: it shines for a moment.
#[derive(Component, Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Glowing {
    /// Only for the rules: a client is told when it ends.
    #[serde(skip)]
    left: f32,
}

/// How a character is seen. Only in the lighthouse: without it, it is seen as
/// everywhere else.
#[derive(Component, Clone, Debug, Default, PartialEq, Eq)]
pub struct Shade {
    /// Not in the dark: seen by everybody.
    pub is_lit: bool,
    /// Players who can see it.
    seen_by: Vec<Entity>,
}

impl Shade {
    pub fn is_seen_by(&self, player: Entity) -> bool {
        self.seen_by.contains(&player)
    }
}

/// A round light on the ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Light {
    pub at: Vec2,
    pub radius: f32,
    /// Whether it comes from a brazier.
    pub is_fire: bool,
}

impl Light {
    pub fn reaches(&self, point: Vec2) -> bool {
        self.at.distance_squared(point) <= self.radius * self.radius
    }
}

/// Everything that shines in the lighthouses. The client draws its lights with
/// the same radii, so what is seen is what counts.
#[derive(SystemParam)]
pub struct Lights<'w, 's> {
    braziers: Query<'w, 's, (&'static Position, &'static Fixture)>,
    glowing: Query<'w, 's, &'static Position, With<Glowing>>,
    spells: Query<'w, 's, &'static ActiveSpell>,
}

impl Lights<'_, '_> {
    pub fn all(&self) -> Vec<Light> {
        let braziers = self
            .braziers
            .iter()
            .filter(|(_, fixture)| matches!(fixture, Fixture::Brazier { is_lit: true }))
            .map(|(position, _)| Light {
                at: position.0,
                radius: BRAZIER_LIGHT,
                is_fire: true,
            });
        let glowing = self.glowing.iter().map(|position| Light {
            at: position.0,
            radius: GLOW,
            is_fire: false,
        });
        let spells = self
            .spells
            .iter()
            .filter(|spell| is_dark(spell.aim.origin))
            .map(|spell| Light {
                at: spell.aim.origin,
                radius: SPELL_LIGHT,
                is_fire: false,
            });
        braziers.chain(glowing).chain(spells).collect()
    }
}

/// Who acts gives itself away, and so does who is hit.
pub(super) fn kindle(
    mut commands: Commands,
    time: Res<Time>,
    mut events: MessageReader<CombatEvent>,
    busy: Query<Entity, (Or<(With<Casting>, With<Channeling>)>, Without<Dead>)>,
    spells: Query<&ActiveSpell>,
    positions: Query<&Position>,
    mut glowing: Query<(Entity, &mut Glowing)>,
) {
    let mut seen: HashSet<Entity> = busy.iter().collect();
    seen.extend(spells.iter().map(|spell| spell.caster));
    for event in events.read() {
        match *event {
            CombatEvent::Released { caster: who, .. }
            | CombatEvent::Step { caster: who, .. }
            | CombatEvent::Attacked { source: who, .. }
            | CombatEvent::Absorbed { target: who, .. }
            | CombatEvent::Shoved { target: who } => {
                seen.insert(who);
            }
            CombatEvent::Damaged { source, target, .. } => {
                seen.extend(source);
                seen.insert(target);
            }
            _ => {}
        }
    }
    seen.retain(|who| positions.get(*who).is_ok_and(|place| is_dark(place.0)));
    for (entity, mut glow) in &mut glowing {
        // The passing of time is not worth telling the clients.
        let clock = glow.bypass_change_detection();
        clock.left -= time.delta_secs();
        if seen.remove(&entity) {
            clock.left = GLOW_TIME;
        } else if clock.left <= 0.0 {
            commands.entity(entity).remove::<Glowing>();
        }
    }
    for entity in seen {
        commands.entity(entity).insert(Glowing { left: GLOW_TIME });
    }
}

type Shaded<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Position,
        Has<Player>,
        Option<&'static Party>,
        Option<&'static mut Shade>,
    ),
    With<ActorKind>,
>;

/// One sees who is in the light, who is very close, and the members of one's
/// own party wherever they are.
pub(super) fn cast_shadows(mut commands: Commands, lights: Lights, mut characters: Shaded) {
    let viewers: Vec<(Entity, Vec2, Option<Party>)> = characters
        .iter()
        .filter(|(_, position, is_player, ..)| *is_player && is_dark(position.0))
        .map(|(entity, position, _, party, _)| (entity, position.0, party.copied()))
        .collect();
    let lights = lights.all();
    for (entity, position, _, party, shade) in &mut characters {
        if !is_dark(position.0) {
            if shade.is_some() {
                commands.entity(entity).remove::<Shade>();
            }
            continue;
        }
        let is_lit = lights.iter().any(|light| light.reaches(position.0));
        let next = Shade {
            is_lit,
            seen_by: viewers
                .iter()
                .filter(|(viewer, from, side)| {
                    is_lit
                        || *viewer == entity
                        || from.distance(position.0) <= NEAR
                        || (party.is_some() && party == side.as_ref())
                })
                .map(|(viewer, ..)| *viewer)
                .collect(),
        };
        if let Some(mut shade) = shade {
            shade.set_if_neq(next);
        } else {
            commands.entity(entity).insert(next);
        }
    }
}

type Seekers<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static mut Order,
        &'static mut Mover,
        &'static mut AutoAttack,
    ),
    With<Player>,
>;

/// Nobody goes on chasing who has disappeared in the dark.
pub(super) fn lose_sight(mut players: Seekers, shades: Query<&Shade>) {
    for (player, mut order, mut mover, mut auto) in &mut players {
        let (Order::Attack(unit) | Order::Cast { unit, .. }) = *order else {
            continue;
        };
        if shades
            .get(unit)
            .is_ok_and(|shade| !shade.is_seen_by(player))
        {
            *order = Order::None;
            auto.target = None;
            mover.stop();
        }
    }
}
