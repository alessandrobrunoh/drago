//! The bodies of the players: who they are is told by their rune, and what they
//! do by [`Visual`]. The flat picture stays only for who has no model yet.

use bevy::{
    ecs::entity::EntityHashMap, mesh::MeshTag, platform::collections::HashMap, prelude::*,
    world_serialization::WorldInstanceReady,
};

use super::{
    paint::{Paint, Paints},
    stand, turned,
};
use crate::{
    actors::{ActorKind, Allegiance, side_of},
    battle::Team,
    combat::definition::Side,
    dungeons::masquerade::Guise,
    items::{
        catalog::{ItemId, Rune},
        inventory::{Held, Worn},
    },
    mounts::Riding,
    online::LocalPlayer,
    render::{
        DrawSet, Drawn, dungeons,
        sprites::{Act, Gesture, Visual, look},
    },
    state::AppState,
    world::grid::Map,
};

/// Seconds to pass from a movement to the next one.
const BLEND: f32 = 0.11;
/// Seconds of an attack seen before its blow, that the rules do not announce.
const SUDDEN: f32 = 0.12;

/// Who a body is, by its file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Hero {
    Tank,
    Fire,
    Holy,
    Arcane,
}

impl Hero {
    const ALL: [Self; 4] = [Self::Tank, Self::Fire, Self::Holy, Self::Arcane];

    fn file(self) -> &'static str {
        ["tank", "fire", "holy", "arcane"][self as usize]
    }

    /// The rune makes the role. Without one, the weapon says what is likely.
    fn of(rune: Option<Rune>, style: Style) -> Self {
        match rune {
            Some(Rune::Stone) => Self::Tank,
            Some(Rune::Fire) => Self::Fire,
            Some(Rune::Holy) => Self::Holy,
            Some(Rune::Arcane) => Self::Arcane,
            None => match style {
                Style::Greatsword => Self::Tank,
                Style::Sabre | Style::Bow => Self::Fire,
                Style::Staff => Self::Holy,
            },
        }
    }
}

/// How a weapon is held: every body knows how to use them all.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Style {
    Greatsword,
    Sabre,
    Staff,
    Bow,
}

/// A movement of a weapon, in the order of the files.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Move {
    Idle,
    Run,
    Attack,
    Cast,
    Hit,
    Death,
}

/// Movements that a file has for each weapon.
const MOVES: usize = 6;

impl Style {
    /// Seconds of the attack and of the spell when the blow lands, and how long
    /// all the movements are.
    fn times(self) -> ([f32; 2], [f32; MOVES]) {
        match self {
            Self::Greatsword => ([0.5, 0.44], [2.4, 0.6, 1.05, 1.0, 0.42, 1.3]),
            Self::Sabre => ([0.32, 0.36], [2.4, 0.52, 0.78, 0.8, 0.42, 1.3]),
            Self::Staff => ([0.42, 0.42], [2.4, 0.6, 0.95, 1.0, 0.42, 1.3]),
            Self::Bow => ([0.56, 0.6], [2.4, 0.54, 0.9, 1.0, 0.42, 1.3]),
        }
    }

    /// Which movement shows an act, and at which second.
    fn pose(self, act: Act) -> (Move, f32) {
        let ([attack, cast], long) = self.times();
        let length = |it: Move| long[it as usize];
        let blow = |kind: Gesture| match kind {
            Gesture::Weapon => (Move::Attack, attack),
            Gesture::Spell => (Move::Cast, cast),
        };
        match act {
            Act::Idle(clock) => (Move::Idle, clock.rem_euclid(length(Move::Idle))),
            Act::Run(cycle) => (Move::Run, cycle.rem_euclid(1.0) * length(Move::Run)),
            Act::Ready { kind, part } => {
                let (it, blow) = blow(kind);
                (it, part.clamp(0.0, 1.0) * blow)
            }
            Act::Released { kind, since } => {
                let (it, blow) = blow(kind);
                let at = blow - SUDDEN + since * (1.0 + SUDDEN);
                (it, at.max(0.0).min(length(it) - 0.01))
            }
            Act::Held { kind, since } => {
                // The end of the blow, kept with a breath for as long as it lasts.
                let (it, blow) = blow(kind);
                (it, blow + 0.05 * (since * 9.0).sin().abs())
            }
            Act::Hurt(part) => (Move::Hit, part.clamp(0.0, 1.0) * length(Move::Hit)),
            Act::Dead(since) => (Move::Death, since.min(length(Move::Death) - 0.01)),
        }
    }
}

/// What a person holds, by its file.
fn weapon(id: ItemId) -> Option<(&'static str, Style)> {
    Some(match id {
        ItemId::RunicFlamberge | ItemId::RunicFlamberge2 | ItemId::RunicFlamberge3 => {
            ("flamberge", Style::Greatsword)
        }
        ItemId::RunicSabre | ItemId::RunicSabre2 | ItemId::RunicSabre3 => ("sabre", Style::Sabre),
        ItemId::RunicRod | ItemId::RunicRod2 | ItemId::RunicRod3 => ("rod", Style::Staff),
        ItemId::RunicCrook | ItemId::RunicCrook2 | ItemId::RunicCrook3 => ("crook", Style::Staff),
        ItemId::RunicLongbow | ItemId::RunicLongbow2 | ItemId::RunicLongbow3 => {
            ("longbow", Style::Bow)
        }
        ItemId::RunicRecurve | ItemId::RunicRecurve2 | ItemId::RunicRecurve3 => {
            ("recurve", Style::Bow)
        }
        _ => return None,
    })
}

/// All that decides how a body is made. When it changes, it is made again.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
struct Figure {
    hero: Hero,
    weapon: Option<&'static str>,
    style: Style,
    is_red: bool,
}

/// The body of a character, on the character.
#[derive(Component)]
pub struct Solid {
    body: Entity,
    figure: Figure,
}

/// The character of a body, on the body.
#[derive(Component)]
struct Owner(Entity);

/// What moves a body, once its file is there.
#[derive(Component)]
struct Moving {
    player: Entity,
    now: Move,
    /// The one before, and how much of the new one is seen.
    before: Option<Move>,
    part: f32,
}

/// Pieces of a body that wear a [`Paint`].
#[derive(Component, Default)]
struct Pieces(Vec<Entity>);

/// The movements of each body.
#[derive(Resource)]
struct Choreographies(HashMap<Hero, (Handle<AnimationGraph>, Vec<AnimationNodeIndex>)>);

/// Files of what is held.
const WEAPONS: [&str; 6] = ["flamberge", "sabre", "rod", "crook", "longbow", "recurve"];

/// The bodies of the four and their weapons, kept in memory.
#[derive(Resource)]
pub struct Wardrobe {
    /// As they are in the files that are still loading, with the picture of
    /// the red side of who has one.
    raw: Vec<(&'static str, Handle<WorldAsset>, Option<Handle<Image>>)>,
    /// Ready to be spawned, for the blue side and for the red one.
    ready: HashMap<&'static str, [Handle<WorldAsset>; 2]>,
}

impl Wardrobe {
    pub fn is_ready(&self) -> bool {
        self.raw.is_empty()
    }

    fn get(&self, file: &str, is_red: bool) -> Option<Handle<WorldAsset>> {
        Some(self.ready.get(file)?[usize::from(is_red)].clone())
    }
}

pub struct PeoplePlugin;

impl Plugin for PeoplePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, open_wardrobe)
            .add_systems(
                Update,
                (
                    dress,
                    embody.in_set(DrawSet::Dress),
                    (place, act, paint).chain().in_set(DrawSet::Effects),
                ),
            )
            .add_observer(prepare);
    }
}

fn open_wardrobe(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    let scene =
        |name: &str| assets.load(GltfAssetLabel::Scene(0).from_asset(format!("models/{name}.glb")));
    let mut raw: Vec<_> = WEAPONS.map(|name| (name, scene(name), None)).into();
    let mut moves = HashMap::default();
    for hero in Hero::ALL {
        let red = assets.load(format!("models/{}-red.png", hero.file()));
        raw.push((hero.file(), scene(hero.file()), Some(red)));
        let file = format!("models/{}.glb", hero.file());
        let clips = (0..MOVES * 4)
            .map(|clip| assets.load(GltfAssetLabel::Animation(clip).from_asset(file.clone())));
        let (graph, nodes) = AnimationGraph::from_clips(clips);
        moves.insert(hero, (graphs.add(graph), nodes));
    }
    commands.insert_resource(Wardrobe {
        raw,
        ready: HashMap::default(),
    });
    commands.insert_resource(Choreographies(moves));
}

/// Paints what has just been read, before anybody wears it.
fn dress(
    assets: Res<AssetServer>,
    types: Res<AppTypeRegistry>,
    materials: Res<Assets<StandardMaterial>>,
    mut wardrobe: ResMut<Wardrobe>,
    mut scenes: ResMut<Assets<WorldAsset>>,
    mut paints: ResMut<Assets<Paint>>,
    mut known: ResMut<Paints>,
) {
    if wardrobe.is_ready() {
        return;
    }
    let Wardrobe { raw, ready } = &mut *wardrobe;
    raw.retain(|(name, scene, red)| {
        let has_red = red
            .as_ref()
            .is_none_or(|red| assets.is_loaded_with_dependencies(red));
        if !has_red || !assets.is_loaded_with_dependencies(scene) {
            return true;
        }
        let mut copy = |red: Option<&Handle<Image>>| {
            let source = scenes.get(scene)?;
            known.dress(source, red, &types, &materials, &mut paints)
        };
        let Some(blue) = copy(None) else {
            return true;
        };
        let red = red.as_ref().and_then(|red| copy(Some(red)));
        let blue = scenes.add(blue);
        let red = red.map_or_else(|| blue.clone(), |red| scenes.add(red));
        ready.insert(name, [blue, red]);
        false
    });
}

type Seen = (
    Entity,
    &'static ActorKind,
    &'static Drawn,
    Option<&'static Guise>,
    Option<&'static Held>,
    Option<&'static Worn>,
    Option<&'static Team>,
    Has<Riding>,
    Option<&'static Solid>,
);

/// Gives a body to every person, and another one when it changes weapon or rune.
fn embody(
    mut commands: Commands,
    map: Res<Map>,
    wardrobe: Res<Wardrobe>,
    people: Query<Seen, With<Visual>>,
    stances: Query<Allegiance>,
    me: Query<Entity, With<LocalPlayer>>,
    bodies: Query<(Entity, &Owner)>,
) {
    let me = me.single().ok().and_then(|me| stances.get(me).ok());
    let mut wanted: EntityHashMap<()> = EntityHashMap::default();
    for (entity, kind, drawn, guise, held, worn, team, is_riding, solid) in &people {
        // There are no animals to ride yet.
        let is_person = look(*kind, guise) == ActorKind::Player || guise.is_some();
        if !is_person || is_riding {
            if solid.is_some() {
                commands.entity(entity).remove::<Solid>();
            }
            continue;
        }
        wanted.insert(entity, ());
        let held = held.and_then(|held| held.0);
        let rune = held.and_then(|id| {
            let piece = worn?.0.iter().find(|piece| piece.id == id)?;
            piece.rune.filter(|_| !piece.is_rune_broken)
        });
        let in_hand = held.and_then(weapon);
        let style = in_hand.map_or(Style::Sabre, |(_, style)| style);
        // In a battle the colours are those of the teams, elsewhere red is who
        // can be fought.
        let is_enemy = || {
            let other = stances.get(entity).ok();
            me.zip(other)
                .is_some_and(|(me, other)| side_of(me.into(), other.into()) == Side::Hostile)
        };
        let figure = Figure {
            hero: Hero::of(rune, style),
            weapon: in_hand.map(|(file, _)| file),
            style,
            is_red: team.map_or_else(is_enemy, |team| *team == Team::Red),
        };
        if solid.is_some_and(|solid| solid.figure == figure) {
            continue;
        }
        // Until the file is there, the old one or the flat picture will do.
        let has_weapon = figure
            .weapon
            .is_none_or(|file| wardrobe.ready.contains_key(file));
        let Some(scene) = wardrobe
            .get(figure.hero.file(), figure.is_red)
            .filter(|_| has_weapon)
        else {
            continue;
        };
        if let Some(solid) = solid {
            commands.entity(solid.body).despawn();
        }
        let body = commands
            .spawn((
                Owner(entity),
                figure,
                WorldAssetRoot(scene),
                Transform::from_translation(stand(&map, drawn.0)),
                Pieces::default(),
                // Shown when it can move, or it would stand with open arms.
                Visibility::Hidden,
                DespawnOnExit(AppState::Playing),
            ))
            .id();
        commands.entity(entity).insert(Solid { body, figure });
    }
    for (body, owner) in &bodies {
        if !wanted.contains_key(&owner.0) {
            commands.entity(body).despawn();
        }
    }
}

/// Starts the movements of a body and puts the weapon in its hand.
fn prepare(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    wardrobe: Res<Wardrobe>,
    moves: Res<Choreographies>,
    figures: Query<&Figure>,
    mut bodies: Query<&mut Pieces>,
    parents: Query<&ChildOf>,
    children: Query<&Children>,
    painted: Query<(), With<MeshMaterial3d<Paint>>>,
    names: Query<&Name>,
    mut players: Query<&mut AnimationPlayer>,
) {
    // A body, or the weapon that has just got to its hand.
    let root = std::iter::once(ready.entity)
        .chain(parents.iter_ancestors(ready.entity))
        .find(|root| figures.contains(*root));
    if let Some(mut pieces) = root.and_then(|root| bodies.get_mut(root).ok()) {
        let parts = children.iter_descendants(ready.entity);
        pieces
            .0
            .extend(parts.filter(|part| painted.contains(*part)));
    }
    let Ok(figure) = figures.get(ready.entity) else {
        return;
    };
    let (graph, nodes) = &moves.0[&figure.hero];
    for part in children.iter_descendants(ready.entity) {
        if let Ok(mut player) = players.get_mut(part) {
            player
                .play(nodes[figure.style as usize * MOVES])
                .set_speed(0.0);
            commands
                .entity(part)
                .insert(AnimationGraphHandle(graph.clone()));
            commands.entity(ready.entity).insert(Moving {
                player: part,
                now: Move::Idle,
                before: None,
                part: 1.0,
            });
        }
        let is_hand = names.get(part).is_ok_and(|name| name.as_str() == "weapon");
        if is_hand
            && let Some(file) = figure.weapon
            && let Some(weapon) = wardrobe.get(file, figure.is_red)
        {
            commands.entity(part).with_child(WorldAssetRoot(weapon));
        }
    }
}

/// Where the character is, looking where it looks.
fn place(
    map: Res<Map>,
    owners: Query<(&Visual, &Drawn, &InheritedVisibility, Has<dungeons::Unseen>), Without<Owner>>,
    mut bodies: Query<(&Owner, &mut Transform, &mut Visibility, Has<Moving>)>,
) {
    for (owner, mut place, mut visibility, is_moving) in &mut bodies {
        let Ok((visual, drawn, is_shown, is_unseen)) = owners.get(owner.0) else {
            continue;
        };
        let push = visual.push_on_ground();
        place.translation = stand(&map, drawn.0) + Vec3::new(push.x, 0.0, push.y);
        place.rotation = turned(visual.heading());
        visibility.set_if_neq(if is_moving && is_shown.get() && !is_unseen {
            Visibility::Visible
        } else {
            Visibility::Hidden
        });
    }
}

/// Moves the bodies as their characters do.
fn act(
    time: Res<Time>,
    moves: Res<Choreographies>,
    owners: Query<&Visual>,
    mut bodies: Query<(&Owner, &Figure, &mut Moving)>,
    mut players: Query<&mut AnimationPlayer>,
) {
    for (owner, figure, mut moving) in &mut bodies {
        let (Ok(visual), Ok(mut player)) = (owners.get(owner.0), players.get_mut(moving.player))
        else {
            continue;
        };
        let (wanted, at) = figure.style.pose(visual.act());
        if wanted != moving.now {
            moving.before = Some(moving.now);
            moving.now = wanted;
            moving.part = 0.0;
        }
        moving.part = (moving.part + time.delta_secs() / BLEND).min(1.0);
        let nodes = &moves.0[&figure.hero].1;
        let node = |it: Move| nodes[figure.style as usize * MOVES + it as usize];
        let before = moving.before.filter(|_| moving.part < 1.0);
        let known: Vec<AnimationNodeIndex> =
            player.playing_animations().map(|(node, _)| *node).collect();
        for other in known {
            if other != node(wanted) && before.is_none_or(|it| other != node(it)) {
                player.stop(other);
            }
        }
        if let Some(before) = before {
            player.play(node(before)).set_weight(1.0 - moving.part);
        }
        player
            .play(node(wanted))
            .set_speed(0.0)
            .set_weight(moving.part)
            .seek_to(at);
    }
}

/// Tells each piece how its character looks for now.
fn paint(owners: Query<&Visual>, bodies: Query<(&Owner, &Pieces)>, mut tags: Query<&mut MeshTag>) {
    for (owner, pieces) in &bodies {
        let Ok(visual) = owners.get(owner.0) else {
            continue;
        };
        let tag = MeshTag::from(visual.mood());
        for piece in &pieces.0 {
            if let Ok(mut old) = tags.get_mut(*piece) {
                old.set_if_neq(tag.clone());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_blow_of_a_movement_is_seen_when_it_lands() {
        for style in [Style::Greatsword, Style::Sabre, Style::Staff, Style::Bow] {
            let ([attack, cast], _) = style.times();
            for (kind, blow) in [(Gesture::Weapon, attack), (Gesture::Spell, cast)] {
                let (_, ready) = style.pose(Act::Ready { kind, part: 1.0 });
                assert_eq!(ready, blow);
                let (_, after) = style.pose(Act::Released { kind, since: 0.15 });
                assert!((after - blow).abs() < 0.06, "{style:?} {after} {blow}");
            }
        }
    }

    #[test]
    fn a_rune_makes_the_role() {
        assert_eq!(Hero::of(Some(Rune::Stone), Style::Staff), Hero::Tank);
        assert_eq!(Hero::of(Some(Rune::Arcane), Style::Bow), Hero::Arcane);
        assert_eq!(Hero::of(None, Style::Staff), Hero::Holy);
    }
}
