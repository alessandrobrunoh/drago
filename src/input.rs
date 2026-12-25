//! Mouse and keyboard. The rest of the game receives only [`PlayerCommand`]s.

use bevy::{ecs::system::SystemParam, picking::hover::HoverMap, prelude::*, window::PrimaryWindow};

use crate::{
    actors::{ActorKind, Allegiance, player::PlayerCommand, side_of},
    battle::Team,
    combat::{
        cast::{Aim, Cooldowns},
        damage::{Dead, Shielded},
        definition::{Side, Targeting},
        spells::SpellId,
    },
    items::{
        chest::{AtChest, Chest},
        drops::GroundItem,
        inventory::{Inventory, SpellKey},
    },
    online::LocalPlayer,
    render::{DrawSet, Drawn, atlas::Frame, frames, snapped, sprites::height},
    state::AppState,
    ui::chat::is_not_writing,
    world::{grid::Map, iso::to_ground},
};

/// Seconds between two orders while the right button is held down.
const REPEAT: f32 = 0.12;
/// Pixels around a character that still count as pointing at it.
const TOLERANCE: f32 = 10.0;

const KEYS: [(KeyCode, SpellKey); 6] = [
    (KeyCode::KeyQ, SpellKey::Q),
    (KeyCode::KeyW, SpellKey::W),
    (KeyCode::KeyE, SpellKey::E),
    (KeyCode::KeyR, SpellKey::R),
    (KeyCode::KeyD, SpellKey::D),
    (KeyCode::KeyF, SpellKey::F),
];

/// Spell waiting for the click that aims it.
#[derive(Resource, Default, Debug)]
pub struct Aiming(pub Option<SpellId>);

/// What the mouse points at in the world. Empty when it is over the interface.
#[derive(Resource, Default, Debug)]
pub struct Pointer {
    pub ground: Option<Vec2>,
    /// Character that the spell being aimed can hit.
    pub unit: Option<Entity>,
    pub item: Option<Entity>,
    pub is_on_chest: bool,
}

/// Short text that tells the player why nothing happened.
#[derive(Message, Clone, Copy, Debug)]
pub struct Notice(pub &'static str);

/// A walking order given with a new click, to mark its place.
#[derive(Message, Clone, Copy, Debug)]
pub struct Clicked(pub Vec2);

pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Aiming>()
            .init_resource::<Pointer>()
            .add_message::<Notice>()
            .add_message::<Clicked>()
            .add_systems(
                Update,
                (read_pointer, use_spells.run_if(is_not_writing), use_mouse)
                    .chain()
                    .in_set(DrawSet::Input),
            )
            .add_systems(OnExit(AppState::Playing), stop_aiming);
    }
}

fn stop_aiming(mut aiming: ResMut<Aiming>) {
    aiming.0 = None;
}

/// Things in the world that can be clicked.
#[derive(SystemParam)]
struct Targets<'w, 's> {
    characters: Query<'w, 's, (Allegiance, &'static ActorKind, &'static Drawn), Without<Dead>>,
    items: Query<'w, 's, (Entity, &'static Transform), With<GroundItem>>,
    player: Query<'w, 's, Allegiance, With<LocalPlayer>>,
}

impl Targets<'_, '_> {
    /// Character of the wanted side nearest to the mouse, within a tolerance.
    fn character(&self, mouse: Vec2, side: Side) -> Option<Entity> {
        let me = self.player.single().ok()?;
        let nearest = self
            .characters
            .iter()
            .filter(|(other, ..)| side_of(me.into(), (*other).into()) == side)
            .map(|((entity, ..), kind, drawn)| {
                let half = if *kind == ActorKind::Dragon {
                    52.0
                } else {
                    11.0
                };
                let feet = snapped(drawn.0);
                let body = Rect::from_corners(
                    feet - Vec2::new(half, 4.0),
                    feet + Vec2::new(half, height(*kind)),
                );
                (entity, mouse.distance(mouse.clamp(body.min, body.max)))
            })
            .filter(|(_, distance)| *distance <= TOLERANCE)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(entity, _)| entity);
        // Healing without pointing at anybody is for oneself.
        nearest.or(match side {
            Side::Allied => Some(me.0),
            Side::Hostile => None,
        })
    }

    fn item(&self, mouse: Vec2) -> Option<Entity> {
        self.items
            .iter()
            .find(|(_, transform)| {
                let middle = transform.translation.truncate() + Vec2::new(0.0, 12.0);
                middle.distance(mouse) < 16.0
            })
            .map(|(entity, _)| entity)
    }
}

fn read_pointer(
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &Transform), With<Camera2d>>,
    hovered: Res<HoverMap>,
    interface: Query<(), With<Node>>,
    map: Res<Map>,
    aiming: Res<Aiming>,
    targets: Targets,
    mut pointer: ResMut<Pointer>,
) {
    *pointer = Pointer::default();
    let is_over_interface = hovered
        .values()
        .flat_map(|entities| entities.keys())
        .any(|entity| interface.contains(*entity));
    if is_over_interface {
        return;
    }
    let (camera, transform) = *camera;
    let Some(mouse) = window.cursor_position().and_then(|cursor| {
        camera
            .viewport_to_world_2d(&GlobalTransform::from(*transform), cursor)
            .ok()
    }) else {
        return;
    };
    pointer.ground = Some(to_ground(mouse));
    pointer.item = targets.item(mouse);
    let chest: &Frame = &frames::CHEST[0][0];
    pointer.is_on_chest = chest
        .bounds(snapped(map.arena.chest))
        .inflate(3.0)
        .contains(mouse);
    if let Some(Targeting::Unit(side)) = aiming.0.map(|spell| spell.def().targeting) {
        pointer.unit = targets.character(mouse, side);
    }
}

type SpellOwner<'w, 's> = Single<
    'w,
    's,
    (
        &'static Inventory,
        &'static Cooldowns,
        Has<Dead>,
        Has<Shielded>,
        Has<Team>,
    ),
    With<LocalPlayer>,
>;

fn use_spells(
    keys: Res<ButtonInput<KeyCode>>,
    player: SpellOwner,
    pointer: Res<Pointer>,
    mut aiming: ResMut<Aiming>,
    mut commands: MessageWriter<PlayerCommand>,
    mut notices: MessageWriter<Notice>,
) {
    let (inventory, cooldowns, is_dead, is_shielded, is_in_battle) = *player;
    if is_dead || keys.just_pressed(KeyCode::Escape) {
        aiming.0 = None;
        return;
    }
    for (code, key) in KEYS {
        if !keys.just_pressed(code) {
            continue;
        }
        let Some(spell) = inventory.spell(key) else {
            notices.write(Notice("Nessun oggetto per questa spell"));
            continue;
        };
        if is_shielded && is_in_battle {
            notices.write(Notice("Esci dalla base per lanciare le spell"));
        } else if !cooldowns.is_ready(spell) {
            notices.write(Notice("Spell in ricarica"));
        } else if spell.def().targeting == Targeting::Caster {
            aiming.0 = None;
            commands.write(PlayerCommand::Cast {
                spell,
                aim: Aim {
                    point: pointer.ground.unwrap_or_default(),
                    unit: None,
                },
            });
        } else {
            aiming.0 = Some(spell);
        }
    }
    // The equipment can change while a spell is being aimed.
    if aiming.0.is_some_and(|spell| !inventory.knows(spell)) {
        aiming.0 = None;
    }
}

#[derive(Default)]
struct Held {
    since: f32,
    /// The button was pressed to cancel a spell, not to walk.
    is_cancel: bool,
}

fn use_mouse(
    time: Res<Time>,
    buttons: Res<ButtonInput<MouseButton>>,
    pointer: Res<Pointer>,
    chest: Res<Chest>,
    player: Single<(Has<Dead>, Has<AtChest>), With<LocalPlayer>>,
    mut aiming: ResMut<Aiming>,
    mut held: Local<Held>,
    mut commands: MessageWriter<PlayerCommand>,
    mut notices: MessageWriter<Notice>,
    mut clicks: MessageWriter<Clicked>,
) {
    let (is_dead, is_at_chest) = *player;
    if is_dead {
        return;
    }
    let Some(ground) = pointer.ground else {
        return;
    };
    let left = buttons.just_pressed(MouseButton::Left);
    let right = buttons.just_pressed(MouseButton::Right);

    if let Some(spell) = aiming.0 {
        if right {
            aiming.0 = None;
            held.is_cancel = true;
        } else if left {
            let needs_unit = matches!(spell.def().targeting, Targeting::Unit(_));
            if needs_unit && pointer.unit.is_none() {
                notices.write(Notice("Serve un bersaglio"));
                return;
            }
            aiming.0 = None;
            commands.write(PlayerCommand::Cast {
                spell,
                aim: Aim {
                    point: ground,
                    unit: pointer.unit,
                },
            });
        }
        return;
    }

    if left || right {
        held.is_cancel = false;
        held.since = 0.0;
        if let Some(item) = pointer.item {
            commands.write(PlayerCommand::PickUp(item));
            held.is_cancel = true;
            return;
        }
        if pointer.is_on_chest {
            if chest.is_unlocked || is_at_chest {
                commands.write(PlayerCommand::OpenChest);
            } else {
                notices.write(Notice("La cassa si apre solo quando il drago è sconfitto"));
            }
            held.is_cancel = true;
            return;
        }
    }
    if right {
        clicks.write(Clicked(ground));
        commands.write(PlayerCommand::MoveTo(ground));
    } else if buttons.pressed(MouseButton::Right) && !held.is_cancel {
        held.since += time.delta_secs();
        if held.since >= REPEAT {
            held.since = 0.0;
            commands.write(PlayerCommand::MoveTo(ground));
        }
    }
}
