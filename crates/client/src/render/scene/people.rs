//! The bodies of who lives in the world: players and their animals, enemies, the
//! people of the city. Who they are is told by [`Shape`], and what they do by
//! [`Visual`]. The flat picture stays only for who has no model yet.

use std::f32::consts::FRAC_PI_4;

use bevy::{
    asset::LoadState,
    ecs::{entity::EntityHashMap, query::QueryItem},
    mesh::MeshTag,
    platform::collections::HashMap,
    prelude::*,
    world_serialization::WorldInstanceReady,
};

use super::{
    paint::{self, Paint, Paints},
    shapes::{Hero, Shape, Style, WEAPONS, weapon},
    stand, turned,
};
use crate::{
    actors::{ActorKind, Allegiance, Facing, Position, side_of},
    battle::Team,
    combat::definition::Side,
    dungeons::masquerade::Guise,
    items::{
        catalog::NpcId,
        inventory::{Held, Worn},
    },
    mounts::{Parked, Riding},
    online::LocalPlayer,
    render::{
        DrawSet, Drawn, dungeons,
        sprites::{Act, Visual, look},
    },
    state::AppState,
    world::grid::Map,
};

/// Seconds to pass from a movement to the next one.
const BLEND: f32 = 0.11;
/// Metres from the feet of a rider to the saddle where the hips go.
const SEAT: f32 = 0.62;

/// All that decides how a body is made. When it changes, it is made again.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
struct Figure {
    shape: Shape,
    weapon: Option<&'static str>,
    /// Who is in the saddle.
    rider: Option<Hero>,
    is_red: bool,
}

impl Figure {
    /// Alone, with empty hands and the colour of nobody.
    fn plain(shape: Shape) -> Self {
        Self {
            shape,
            weapon: None,
            rider: None,
            is_red: false,
        }
    }
}

/// Somebody of the city, where it stands on the ground.
#[derive(Component)]
pub struct Townsfolk {
    pub npc: NpcId,
    pub spot: Vec2,
}

/// The body of a character, on the character.
#[derive(Component)]
pub struct Solid {
    body: Entity,
    figure: Figure,
}

impl Solid {
    /// Whoever looks like a person, on foot or in the saddle.
    pub fn hero(&self) -> Option<Hero> {
        match self.figure.shape {
            Shape::Hero(hero, _) => Some(hero),
            _ => self.figure.rider,
        }
    }
}

/// The character of a body, on the body.
#[derive(Component)]
struct Owner(Entity);

/// Who is carried by another body.
#[derive(Component)]
struct Seated;

/// What moves a body, once its file is there.
#[derive(Component)]
struct Moving {
    player: Entity,
    now: usize,
    /// The one before, and how much of the new one is seen.
    before: Option<usize>,
    part: f32,
}

/// Pieces of a body that wear a [`Paint`].
#[derive(Component, Default)]
struct Pieces(Vec<Entity>);

/// The movements of each file.
#[derive(Resource)]
struct Choreographies(HashMap<&'static str, (Handle<AnimationGraph>, Vec<AnimationNodeIndex>)>);

/// All the bodies and the weapons, kept in memory.
#[derive(Resource)]
pub struct Wardrobe {
    /// As they are in the files that are still loading.
    raw: Vec<(&'static str, Handle<WorldAsset>)>,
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
                    (place, act, tell).chain().in_set(DrawSet::Effects),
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
    let files = WEAPONS.into_iter().chain(Shape::all().map(Shape::file));
    let raw = files.map(|name| (name, scene(name))).collect();
    let mut moves = HashMap::default();
    for shape in Shape::all() {
        let file = format!("models/{}.glb", shape.file());
        let clips = (0..shape.clips())
            .map(|clip| assets.load(GltfAssetLabel::Animation(clip).from_asset(file.clone())));
        let (graph, nodes) = AnimationGraph::from_clips(clips);
        moves.insert(shape.file(), (graphs.add(graph), nodes));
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
    paints: Res<Paints>,
    mut wardrobe: ResMut<Wardrobe>,
    mut scenes: ResMut<Assets<WorldAsset>>,
) {
    if wardrobe.is_ready() {
        return;
    }
    let Wardrobe { raw, ready } = &mut *wardrobe;
    raw.retain(|(name, scene)| {
        if matches!(assets.load_state(scene), LoadState::Failed(_)) {
            return false;
        }
        if !assets.is_loaded_with_dependencies(scene) {
            return true;
        }
        let sides = [false, true].map(|is_red| {
            let source = scenes.get(scene)?;
            paint::dress(source, &paints.of(is_red), &types)
        });
        let [Some(blue), Some(red)] = sides else {
            return true;
        };
        ready.insert(name, [scenes.add(blue), scenes.add(red)]);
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
    Option<&'static Riding>,
);

/// Who has a body, and which one.
fn figure_of(
    (_, kind, _, guise, held, worn, team, riding): &QueryItem<Seen>,
    is_enemy: impl Fn() -> bool,
) -> Option<Figure> {
    let mask = Hero::of_mask(**kind);
    let is_person = look(**kind, *guise) == ActorKind::Player || guise.is_some() || mask.is_some();
    if !is_person {
        return Shape::of_enemy(**kind).map(Figure::plain);
    }
    let rune = held.zip(*worn).and_then(|(held, worn)| worn.rune_of(held));
    let in_hand = held.and_then(|held| held.0).and_then(weapon);
    let style = in_hand.map_or(Style::Sabre, |(_, style)| style);
    let hero = mask.unwrap_or_else(|| Hero::of(rune, style));
    // In a battle the colours are those of the teams, elsewhere red is who can
    // be fought.
    let is_red = team.map_or_else(is_enemy, |team| *team == Team::Red);
    Some(match riding {
        Some(riding) => Figure {
            shape: Shape::of_animal(riding.animal)?,
            weapon: None,
            rider: Some(hero),
            is_red,
        },
        None => Figure {
            shape: Shape::Hero(hero, style),
            weapon: in_hand.map(|(file, _)| file),
            rider: None,
            is_red,
        },
    })
}

/// Gives a body to everybody, and another one when it changes weapon, rune or
/// animal.
fn embody(
    mut commands: Commands,
    map: Res<Map>,
    wardrobe: Res<Wardrobe>,
    people: Query<Seen, With<Visual>>,
    stances: Query<Allegiance>,
    me: Query<Entity, With<LocalPlayer>>,
    parked: Query<(Entity, &Parked, &Position, &Facing)>,
    folk: Query<(Entity, &Townsfolk)>,
    solids: Query<&Solid>,
    bodies: Query<(Entity, &Owner), Without<Seated>>,
) {
    let me = me.single().ok().and_then(|me| stances.get(me).ok());
    let mut wanted: EntityHashMap<(Figure, Transform)> = EntityHashMap::default();
    for person in &people {
        let entity = person.0;
        let is_enemy = || {
            let other = stances.get(entity).ok();
            me.zip(other)
                .is_some_and(|(me, other)| side_of(me.into(), other.into()) == Side::Hostile)
        };
        if let Some(figure) = figure_of(&person, is_enemy) {
            let place = Transform::from_translation(stand(&map, person.2.0));
            wanted.insert(entity, (figure, place));
        }
    }
    let still = |spot: Vec2, heading: f32| {
        Transform::from_translation(stand(&map, spot)).with_rotation(turned(heading))
    };
    for (entity, parked, at, facing) in &parked {
        if let Some(shape) = Shape::of_animal(parked.0) {
            let place = still(at.0, facing.0.to_angle());
            wanted.insert(entity, (Figure::plain(shape), place));
        }
    }
    for (entity, it) in &folk {
        // Towards who looks at the screen.
        let place = still(it.spot, FRAC_PI_4);
        wanted.insert(entity, (Figure::plain(Shape::Townsfolk(it.npc)), place));
    }

    for (&entity, &(figure, place)) in &wanted {
        let solid = solids.get(entity).ok();
        if solid.is_some_and(|solid| solid.figure == figure) {
            continue;
        }
        // Until the files are there, the old one or the flat picture will do.
        let has = |file: &'static str| wardrobe.ready.contains_key(file);
        let has_all = figure.weapon.is_none_or(has)
            && figure
                .rider
                .is_none_or(|hero| has(Shape::Rider(hero).file()));
        let Some(scene) = wardrobe
            .get(figure.shape.file(), figure.is_red)
            .filter(|_| has_all)
        else {
            continue;
        };
        if let Some(solid) = solid {
            commands.entity(solid.body).try_despawn();
        }
        let body = commands
            .spawn((
                Owner(entity),
                figure,
                WorldAssetRoot(scene),
                place,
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
            commands.entity(body).try_despawn();
            if let Ok(mut owner) = commands.get_entity(owner.0) {
                owner.remove::<Solid>();
            }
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
    owners: Query<&Owner>,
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
    let (graph, nodes) = &moves.0[figure.shape.file()];
    let (first, _) = figure.shape.pose(Act::Idle(0.0));
    for part in children.iter_descendants(ready.entity) {
        if let Ok(mut player) = players.get_mut(part) {
            player.play(nodes[first]).set_speed(0.0);
            commands
                .entity(part)
                .insert(AnimationGraphHandle(graph.clone()));
            commands.entity(ready.entity).insert(Moving {
                player: part,
                now: first,
                before: None,
                part: 1.0,
            });
        }
        match names.get(part).map(Name::as_str) {
            Ok("weapon") => {
                if let Some(file) = figure.weapon
                    && let Some(weapon) = wardrobe.get(file, figure.is_red)
                {
                    commands.entity(part).with_child(WorldAssetRoot(weapon));
                }
            }
            Ok("saddle") => {
                if let (Some(hero), Ok(owner)) = (figure.rider, owners.get(ready.entity))
                    && let Some(scene) = wardrobe.get(Shape::Rider(hero).file(), figure.is_red)
                {
                    commands.entity(part).with_child((
                        Owner(owner.0),
                        Seated,
                        Figure {
                            is_red: figure.is_red,
                            ..Figure::plain(Shape::Rider(hero))
                        },
                        WorldAssetRoot(scene),
                        Transform::from_xyz(0.0, -SEAT, 0.0),
                        Pieces::default(),
                    ));
                }
            }
            _ => {}
        }
    }
}

type Placed = (
    &'static Owner,
    &'static mut Transform,
    &'static mut Visibility,
    Has<Moving>,
);

/// Where the character is, looking where it looks. Who only stands never moves
/// from the place where it was put.
fn place(
    map: Res<Map>,
    owners: Query<(&Visual, &Drawn, &InheritedVisibility, Has<dungeons::Unseen>), Without<Owner>>,
    mut bodies: Query<Placed, Without<Seated>>,
) {
    for (owner, mut place, mut visibility, is_moving) in &mut bodies {
        let mut is_shown = true;
        if let Ok((visual, drawn, is_visible, is_unseen)) = owners.get(owner.0) {
            let push = visual.push_on_ground();
            place.translation = stand(&map, drawn.0) + Vec3::new(push.x, 0.0, push.y);
            place.rotation = turned(visual.heading());
            is_shown = is_visible.get() && !is_unseen;
        }
        visibility.set_if_neq(if is_moving && is_shown {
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
        let Ok(mut player) = players.get_mut(moving.player) else {
            continue;
        };
        let doing = match owners.get(owner.0) {
            Ok(visual) => visual.act(),
            // Not all together.
            Err(_) => Act::Idle(time.elapsed_secs() + owner.0.index_u32() as f32 * 0.7),
        };
        let (wanted, at) = figure.shape.pose(doing);
        if wanted != moving.now {
            moving.before = Some(moving.now);
            moving.now = wanted;
            moving.part = 0.0;
        }
        moving.part = (moving.part + time.delta_secs() / BLEND).min(1.0);
        let nodes = &moves.0[figure.shape.file()].1;
        let before = moving.before.filter(|_| moving.part < 1.0);
        let known: Vec<AnimationNodeIndex> =
            player.playing_animations().map(|(node, _)| *node).collect();
        for other in known {
            if other != nodes[wanted] && before.is_none_or(|it| other != nodes[it]) {
                player.stop(other);
            }
        }
        if let Some(before) = before {
            player.play(nodes[before]).set_weight(1.0 - moving.part);
        }
        player
            .play(nodes[wanted])
            .set_speed(0.0)
            .set_weight(moving.part)
            .seek_to(at);
    }
}

/// Tells each piece how its character looks for now.
fn tell(owners: Query<&Visual>, bodies: Query<(&Owner, &Pieces)>, mut tags: Query<&mut MeshTag>) {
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
