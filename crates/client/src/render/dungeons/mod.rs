//! The look of the dungeons: their ground, walls and furniture, and what people
//! click in them and in front of them.
//!
//! The pictures of each dungeon are one after the other in the same groups, in
//! the order of `DungeonId`. What only one of them has is in its own module.

mod dead_dragon;
mod lighthouse;
mod masquerade;

pub use lighthouse::Unseen;
pub use masquerade::FaceChanged;

use std::f32::consts::TAU;

use bevy::{prelude::*, sprite::Anchor};

use super::{
    DrawSet, Zoom,
    atlas::{Atlas, Frame, Sheet, set_color, set_frame},
    frames, names,
    scene::{
        effects::{Canvas, Dab, across, strokes::Stroke},
        objects::{Lid, Stands, model_of},
        stand,
    },
    standing,
};
use crate::{
    actors::Position,
    combat::definition::Look,
    dungeons::{DungeonId, Fixture, Slot, Way},
    input::Pointer,
    items::chest::DungeonChest,
    ui::{GOLD, TEXT},
    world::{
        grid::{Map, Prop, tile_center},
        iso::LAYER_SHADOW,
    },
};

/// Rows of [`frames::TILES`] before those of the dungeons.
const GROUNDS: usize = 11;
/// Pieces of furniture in [`frames::DUNGEON_PROPS`], in the order of the digits
/// of the maps: see `dungeons/slots.rs`.
const PROPS: [Prop; 9] = [
    Prop::Pillar,
    Prop::Boulder,
    Prop::Crystal,
    Prop::DeadTree,
    Prop::Stump,
    Prop::Bush,
    Prop::Fern,
    Prop::Bones,
    Prop::Pebbles,
];
/// Seconds for each frame of a portal.
const PORTAL_FRAME: f32 = 0.11;
const LID_TIME: f32 = 0.4;

/// Name over what is under the mouse.
#[derive(Component)]
struct Sign;

pub(super) struct DungeonsRenderPlugin;

impl Plugin for DungeonsRenderPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                dress.in_set(DrawSet::Dress),
                (turn_portals, open_lids).in_set(DrawSet::Place),
                (write_signs, kindle).in_set(DrawSet::Effects),
            ),
        );
        dead_dragon::build(app);
        lighthouse::build(app);
        masquerade::build(app);
    }
}

/// The dungeon on a tile, void around it included.
fn dungeon_at(at: IVec2) -> Option<DungeonId> {
    Slot::at(tile_center(at)).map(Slot::dungeon)
}

/// Row of [`frames::TILES`] on a tile of a dungeon.
pub(super) fn ground(at: IVec2, is_path: bool) -> Option<usize> {
    Some(GROUNDS + dungeon_at(at)? as usize * 2 + usize::from(is_path))
}

/// Models of the walls of a dungeon: a post, and an arm for each way in which
/// they go on.
pub(super) fn wall_models(at: IVec2) -> Option<[&'static str; 2]> {
    Some(match dungeon_at(at)? {
        DungeonId::DeadDragon => ["dragon-post", "dragon-arm"],
        DungeonId::Lighthouse => ["tower-post", "tower-arm"],
        DungeonId::Masquerade => ["ball-post", "ball-arm"],
    })
}

/// Model of a piece of furniture.
pub(super) fn furniture_model(at: IVec2, prop: Prop) -> Option<&'static str> {
    const MODELS: [[&str; 9]; 3] = [
        [
            "dragon-1", "dragon-2", "dragon-3", "dragon-4", "dragon-5", "dragon-6", "dragon-7",
            "dragon-8", "dragon-9",
        ],
        [
            "light-1", "light-2", "light-3", "light-4", "light-5", "light-6", "light-7", "light-8",
            "light-9",
        ],
        [
            "ball-1", "ball-2", "ball-3", "ball-4", "ball-5", "ball-6", "ball-7", "ball-8",
            "ball-9",
        ],
    ];
    let index = PROPS.iter().position(|other| *other == prop)?;
    Some(MODELS[dungeon_at(at)? as usize][index])
}

/// What is seen where there is no ground.
pub(super) fn night(position: Vec2) -> Option<Color> {
    Some(match Slot::at(position)?.dungeon() {
        DungeonId::DeadDragon => dead_dragon::NIGHT,
        DungeonId::Lighthouse => lighthouse::NIGHT,
        DungeonId::Masquerade => masquerade::NIGHT,
    })
}

/// First picture of a fixture, for its size too.
pub fn picture(fixture: Fixture) -> (Sheet, &'static Frame) {
    match fixture {
        Fixture::Portal(slot) => (Sheet::Dungeons, &frames::PORTALS[row(slot, false)][0]),
        Fixture::Exit(slot) => (Sheet::Dungeons, &frames::PORTALS[row(slot, true)][0]),
        Fixture::Passage {
            dungeon,
            way,
            is_open,
        } => (Sheet::Dungeons, &passage(dungeon, way, is_open)[0]),
        Fixture::Chest | Fixture::SmallChest => (Sheet::Environment, &frames::CHEST[0][0]),
        Fixture::Brazier { is_lit } => (Sheet::Dungeons, &frames::BRAZIERS[usize::from(is_lit)][0]),
    }
}

/// Each way closed and then open, in the order of [`Way`], for each dungeon.
fn passage(dungeon: DungeonId, way: Way, is_open: bool) -> &'static [Frame] {
    const WAYS: usize = 5;
    let row = (dungeon as usize * WAYS + way as usize) * 2 + usize::from(is_open);
    &frames::PASSAGES[row]
}

fn row(slot: Slot, is_exit: bool) -> usize {
    slot.dungeon() as usize * 2 + usize::from(is_exit)
}

/// What is written over a fixture, from the top.
fn sign(fixture: Fixture) -> [&'static str; 2] {
    match fixture {
        Fixture::Portal(slot) => [slot.dungeon().def().name, "Clic per entrare"],
        Fixture::Exit(_) => ["Uscita", "Clic per tornare indietro"],
        Fixture::Passage {
            dungeon,
            way,
            is_open,
        } => sign_of_way(way, is_open, dungeon == DungeonId::Lighthouse),
        Fixture::Chest => ["Cassa", "Si apre quando cade il boss"],
        Fixture::SmallChest => ["Cassa piccola", "Si apre senza nemici vicini"],
        Fixture::Brazier { is_lit: false } => ["Braciere spento", "Clic per accenderlo"],
        Fixture::Brazier { is_lit: true } => ["Braciere acceso", "Clic per spegnerlo"],
    }
}

/// The tower climbs, and the other dungeons go down.
fn sign_of_way(way: Way, is_open: bool, climbs: bool) -> [&'static str; 2] {
    let name = match way {
        Way::On if climbs => "Scala che sale",
        Way::On => "Scala che scende",
        Way::Back if climbs => "Scala che scende",
        Way::Back => "Scala che sale",
        Way::Hole if climbs => "Corda",
        Way::Hole => "Buco",
        Way::Secret => "Passaggio segreto",
        Way::Shortcut => "Scorciatoia",
    };
    let hint = match way {
        Way::Shortcut if !is_open => "Si apre da un altro piano",
        _ if !is_open => "Si apre senza nemici sul piano",
        Way::On => "Clic per andare avanti",
        Way::Back => "Clic per tornare indietro",
        Way::Hole if climbs => "Clic per arrampicarti",
        Way::Hole => "Clic per buttarti giù",
        Way::Secret => "Clic per passare",
        Way::Shortcut => "Clic per cambiare piano",
    };
    [name, hint]
}

fn dress(
    mut commands: Commands,
    atlas: Res<Atlas>,
    map: Res<Map>,
    fixtures: Query<(Entity, &Fixture, &Position), Without<Sprite>>,
) {
    for (entity, &fixture, position) in &fixtures {
        let (sheet, frame) = picture(fixture);
        let mut entity = commands.entity(entity);
        let is_brazier = matches!(fixture, Fixture::Brazier { .. });
        if matches!(fixture, Fixture::Chest | Fixture::SmallChest) {
            entity.insert(Lid::default());
        }
        let (model, size) = model_of(fixture);
        entity.insert(Stands {
            model,
            at: if is_brazier {
                lighthouse::plinth_spot(position.0)
            } else {
                position.0
            },
            size,
        });
        if is_brazier {
            // Its plinth is furniture, and has the shadow.
            entity.insert((
                atlas.sprite(sheet, frame),
                lighthouse::on_plinth(&map, position.0),
            ));
            continue;
        }
        let place = standing(&map, position.0);
        entity.insert((atlas.sprite(sheet, frame), place));
        if matches!(fixture, Fixture::Passage { .. }) {
            // It is part of the ground.
            continue;
        }
        entity.with_child((
            atlas.sprite(Sheet::Environment, &frames::SHADOW_MEDIUM[0][0]),
            Transform::from_xyz(0.0, 0.0, LAYER_SHADOW - place.translation.z),
        ));
    }
}

fn turn_portals(
    time: Res<Time>,
    pointer: Res<Pointer>,
    mut portals: Query<(
        Entity,
        &Fixture,
        &Position,
        &Visibility,
        &mut Sprite,
        &mut Anchor,
    )>,
) {
    for (entity, fixture, position, visibility, mut sprite, mut anchor) in &mut portals {
        // Its model is there: nobody sees the flat picture.
        if *visibility == Visibility::Hidden {
            continue;
        }
        // The flames of two braziers never move together.
        let phase = position.0.x.abs() as usize * 3;
        let step = (time.elapsed_secs() / PORTAL_FRAME) as usize + phase;
        let frames: Option<&[Frame]> = match *fixture {
            Fixture::Portal(slot) => Some(&frames::PORTALS[row(slot, false)]),
            Fixture::Exit(slot) => Some(&frames::PORTALS[row(slot, true)]),
            Fixture::Passage {
                dungeon,
                way,
                is_open,
            } => Some(passage(dungeon, way, is_open)),
            Fixture::Chest | Fixture::SmallChest => None,
            Fixture::Brazier { is_lit } => Some(&frames::BRAZIERS[usize::from(is_lit)]),
        };
        if let Some(frames) = frames {
            set_frame(
                &mut sprite,
                &mut anchor,
                &frames[step % frames.len()],
                false,
            );
        }
        let light = if pointer.fixture == Some(entity) {
            1.4
        } else {
            1.0
        };
        set_color(&mut sprite, LinearRgba::rgb(light, light, light).into());
    }
}

/// The fire of the braziers and what turns inside the portals, where the models
/// have taken the place of the flat pictures.
fn kindle(
    (time, map): (Res<Time>, Res<Map>),
    mut canvas: ResMut<Canvas>,
    fixtures: Query<(&Fixture, &Position, &Visibility)>,
) {
    /// Metres from the ground to the coals.
    const COALS: f32 = 0.95;
    for (fixture, position, visibility) in &fixtures {
        if *visibility != Visibility::Hidden {
            continue;
        }
        match *fixture {
            Fixture::Brazier { is_lit: true } => {
                let coals = stand(&map, lighthouse::plinth_spot(position.0)) + Vec3::Y * COALS;
                // A large flame, and a small one that comes out at its side.
                for (tall, side, seed) in [(1.15, -0.03, 0.0), (0.75, 0.15, 0.43)] {
                    let dab = Dab::new(Stroke::Flame, Look::Fire)
                        .seed(position.0.x * 0.37 + seed)
                        .age(0.05)
                        .pull(0.35 + seed);
                    canvas.upright(dab, coals + across() * side, tall * 0.4, tall);
                }
            }
            Fixture::Portal(slot) | Fixture::Exit(slot) => {
                let look = match slot.dungeon() {
                    DungeonId::DeadDragon => Look::Rage,
                    DungeonId::Lighthouse => Look::Frost,
                    DungeonId::Masquerade => Look::Arcane,
                };
                swirl(
                    &mut canvas,
                    look,
                    stand(&map, position.0),
                    time.elapsed_secs(),
                );
            }
            _ => {}
        }
    }
}

/// Three arms that turn around a star, as large as the arch of a portal.
fn swirl(canvas: &mut Canvas, look: Look, foot: Vec3, now: f32) {
    const ARMS: usize = 3;
    // Just in front of the light that fills the arch.
    let middle = foot + Vec3::new(0.0, 1.0, 0.06);
    for arm in 0..ARMS {
        let turn = now * 1.6 + arm as f32 / ARMS as f32 * TAU;
        let dab = Dab::new(Stroke::Cut, look).age(0.42).pull(0.05);
        let ways = [Vec3::X * 0.52, Vec3::Y * 0.85];
        canvas.sweep(dab, middle, ways, [turn, turn + 1.7], [0.3, 0.95]);
    }
    let half = 0.24 + 0.05 * (now * 3.0).sin();
    let core = Dab::new(Stroke::Star, look).pull(0.1);
    canvas.face(core, middle, Vec2::splat(half), now * 0.8);
}

fn open_lids(
    time: Res<Time>,
    mut chests: Query<(&DungeonChest, &mut Lid, &mut Sprite, &mut Anchor)>,
) {
    let frames = &frames::CHEST[0];
    for (chest, mut lid, mut sprite, mut anchor) in &mut chests {
        let way = if chest.0.is_unlocked { 1.0 } else { -1.0 };
        lid.0 = (lid.0 + way * time.delta_secs() / LID_TIME).clamp(0.0, 1.0);
        let index = (lid.0 * (frames.len() - 1) as f32).round() as usize;
        set_frame(&mut sprite, &mut anchor, &frames[index], false);
    }
}

/// Written again when the zoom changes, to stay sharp, and when somebody lights
/// the brazier.
fn write_signs(
    mut commands: Commands,
    atlas: Res<Atlas>,
    zoom: Res<Zoom>,
    pointer: Res<Pointer>,
    fixtures: Query<(&Fixture, Option<&DungeonChest>)>,
    old: Query<Entity, With<Sign>>,
    mut last: Local<Option<(Entity, Fixture)>>,
) {
    let under = pointer
        .fixture
        .and_then(|entity| Some((entity, fixtures.get(entity).ok()?)));
    let now = under.map(|(entity, (fixture, _))| (entity, *fixture));
    if *last == now && !zoom.is_changed() {
        return;
    }
    *last = now;
    for sign in &old {
        commands.entity(sign).despawn();
    }
    let Some((entity, (&fixture, chest))) = under else {
        return;
    };
    let [name, mut hint] = sign(fixture);
    if chest.is_some_and(|chest| chest.0.is_unlocked) {
        hint = "Clic per aprire";
    }
    let top = f32::from(picture(fixture).1.ay);
    for (text, color, rise) in [(name, GOLD, top + 16.0), (hint, TEXT, top + 6.0)] {
        commands
            .entity(entity)
            // The picture under it can be hidden: see `scene/props.rs`.
            .with_child((
                Sign,
                Visibility::Visible,
                names::line(&atlas, &zoom, text, color, rise),
            ));
    }
}
