//! Mouse and keyboard. The rest of the game receives only [`PlayerCommand`]s.

use bevy::{
    ecs::system::SystemParam,
    input::mouse::{AccumulatedMouseScroll, MouseScrollUnit},
    picking::hover::HoverMap,
    prelude::*,
    window::PrimaryWindow,
};

use crate::{
    actors::{ActorKind, Allegiance, Stance, player::PlayerCommand, side_of},
    battle::Team,
    combat::{
        cast::{self, Aim, Casting, Channeling, Cooldowns, Refusal},
        damage::{Dead, Shielded},
        definition::{Side, Targeting},
        fight::InCombat,
        mana::Mana,
        shove::Shove,
        spells::SpellId,
        status::Statuses,
    },
    config::CAST_BUFFER,
    items::{
        chest::{AtChest, Chest},
        drops::GroundItem,
        inventory::{Inventory, SpellKey},
    },
    mounts::{Calling, Riding},
    online::LocalPlayer,
    render::{Closeness, DrawSet, Drawn, atlas::Frame, frames, snapped, sprites::height},
    selection::Selection,
    settings::{CastMode, Settings},
    state::AppState,
    ui::{chat::is_not_writing, lobby::is_waiting, settings::SettingsWindow},
    world::{grid::Map, iso::TILE_WIDTH},
};

/// Seconds between two orders while the right button is held down.
const REPEAT: f32 = 0.05;
const DOUBLE_CLICK: f64 = 0.3;
/// Pixels around a character that still count as pointing at it.
const TOLERANCE: f32 = 5.0;
/// Pixels within which an aimed spell finds a target on its own.
const ASSISTANCE: f32 = TILE_WIDTH * 2.0;
/// Screen pixels on a touchpad that are worth one notch of the wheel.
const SWIPE: f32 = 80.0;

const KEYS: [(KeyCode, SpellKey); 6] = [
    (KeyCode::KeyQ, SpellKey::Q),
    (KeyCode::KeyW, SpellKey::W),
    (KeyCode::KeyE, SpellKey::E),
    (KeyCode::KeyR, SpellKey::R),
    (KeyCode::KeyD, SpellKey::D),
    (KeyCode::KeyF, SpellKey::F),
];

/// Spell waiting for the click, or for the key to be let go.
#[derive(Resource, Default, Debug)]
pub struct Aiming(pub Option<SpellId>);

/// What the mouse points at in the world.
#[derive(Resource, Default, Debug)]
pub struct Pointer {
    pub ground: Option<Vec2>,
    /// The mouse is over the interface: clicks are not for the world.
    pub is_on_interface: bool,
    /// Enemy right under the mouse.
    pub enemy: Option<Entity>,
    /// Space has no distance limit or aim assistance setting.
    nearest_enemy: Option<Entity>,
    /// Whoever is right under the mouse, friend or enemy, but not oneself.
    pub character: Option<Entity>,
    /// Characters that a spell cast now would take.
    hostile: Option<Entity>,
    allied: Option<Entity>,
    pub item: Option<Entity>,
    pub is_on_chest: bool,
}

impl Pointer {
    /// Character that a spell for one target would hit.
    pub fn unit(&self, targeting: Targeting) -> Option<Entity> {
        match targeting {
            Targeting::Unit(Side::Hostile) => self.hostile,
            Targeting::Unit(Side::Allied) => self.allied,
            _ => None,
        }
    }

    fn aim(&self, spell: SpellId) -> Result<Aim, Notice> {
        let targeting = spell.def().targeting;
        let unit = self.unit(targeting);
        if matches!(targeting, Targeting::Unit(_)) && unit.is_none() {
            return Err(Notice("Nessun bersaglio: punta un nemico"));
        }
        Ok(Aim {
            point: self.ground.unwrap_or_default(),
            unit,
        })
    }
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
                (
                    read_pointer,
                    (
                        (use_spells, use_mount).chain().run_if(is_not_writing),
                        use_mouse,
                        use_wheel,
                    )
                        .chain()
                        .run_if(|window: Res<SettingsWindow>| !window.is_open)
                        .run_if(not(is_waiting)),
                    stop_aiming.run_if(is_waiting),
                )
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
    map: Res<'w, Map>,
    characters:
        Query<'w, 's, (Allegiance, &'static ActorKind, &'static Drawn, Has<Riding>), Without<Dead>>,
    items: Query<'w, 's, (Entity, &'static Transform), With<GroundItem>>,
    player: Query<'w, 's, Allegiance, With<LocalPlayer>>,
}

impl Targets<'_, '_> {
    /// Character of the wanted side nearest to the mouse, with its distance.
    fn nearest(&self, mouse: Vec2, view: Rect, side: Side) -> Option<(Entity, f32)> {
        let me = self.player.single().ok()?;
        self.nearest_of(mouse, view, |other| side_of(me.into(), other) == side)
    }

    fn nearest_other(&self, mouse: Vec2, view: Rect) -> Option<(Entity, f32)> {
        let me = Stance::from(self.player.single().ok()?);
        self.nearest_of(mouse, view, |other| other.entity() != me.entity())
    }

    fn nearest_of(
        &self,
        mouse: Vec2,
        view: Rect,
        is_wanted: impl Fn(Stance) -> bool,
    ) -> Option<(Entity, f32)> {
        self.characters
            .iter()
            .filter(|(other, ..)| is_wanted((*other).into()))
            .filter_map(|((entity, ..), kind, drawn, is_riding)| {
                let half = match kind {
                    ActorKind::Dragon => 39.0,
                    _ if is_riding => 16.0,
                    _ => 8.0,
                };
                let feet = snapped(&self.map, drawn.0);
                let body = Rect::from_corners(
                    feet - Vec2::new(half, 3.0),
                    feet + Vec2::new(half, height(*kind, is_riding)),
                );
                (!view.intersect(body).is_empty())
                    .then(|| (entity, mouse.distance(mouse.clamp(body.min, body.max))))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }

    fn item(&self, mouse: Vec2) -> Option<Entity> {
        self.items
            .iter()
            .find(|(_, transform)| {
                let middle = transform.translation.truncate() + Vec2::new(0.0, 9.0);
                middle.distance(mouse) < 12.0
            })
            .map(|(entity, _)| entity)
    }
}

fn read_pointer(
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &Transform), With<Camera2d>>,
    hovered: Res<HoverMap>,
    interface: Query<(), With<Node>>,
    settings: Res<Settings>,
    targets: Targets,
    mut pointer: ResMut<Pointer>,
) {
    *pointer = Pointer::default();
    let (camera, transform) = *camera;
    let transform = GlobalTransform::from(*transform);
    let world = |point| camera.viewport_to_world_2d(&transform, point).ok();
    let Some(mouse) = window.cursor_position().and_then(world) else {
        return;
    };
    // The dragon exists even when its arena is far off screen.
    let (Some(a), Some(b)) = (world(Vec2::ZERO), world(window.size())) else {
        return;
    };
    let view = Rect::from_corners(a, b);
    let map = &targets.map;
    pointer.ground = Some(map.to_ground(mouse));

    let within = |found: Option<(Entity, f32)>, reach: f32| {
        found
            .filter(|(_, distance)| *distance <= reach)
            .map(|(entity, _)| entity)
    };
    let reach = if settings.assists_aim {
        ASSISTANCE
    } else {
        TOLERANCE
    };
    let enemy = targets.nearest(mouse, view, Side::Hostile);
    pointer.nearest_enemy = enemy.map(|(entity, _)| entity);
    pointer.hostile = within(enemy, reach);
    // Healing without pointing at anybody is for oneself.
    pointer.allied = within(targets.nearest(mouse, view, Side::Allied), TOLERANCE)
        .or_else(|| targets.player.single().ok().map(|me| me.0));

    pointer.is_on_interface = hovered
        .values()
        .flat_map(|entities| entities.keys())
        .any(|entity| interface.contains(*entity));
    if pointer.is_on_interface {
        return;
    }
    pointer.enemy = within(enemy, TOLERANCE);
    pointer.character = within(targets.nearest_other(mouse, view), TOLERANCE);
    pointer.item = targets.item(mouse);
    let chest: &Frame = &frames::CHEST[0][0];
    pointer.is_on_chest = chest
        .bounds(snapped(map, map.arena.chest))
        .inflate(3.0)
        .contains(mouse);
}

type SpellOwner<'w, 's> = Single<
    'w,
    's,
    (
        &'static Inventory,
        &'static Cooldowns,
        &'static Mana,
        &'static Statuses,
        Option<&'static Shove>,
        Has<Dead>,
        Has<Shielded>,
        Has<Team>,
        Has<Riding>,
    ),
    With<LocalPlayer>,
>;

fn use_spells(
    keys: Res<ButtonInput<KeyCode>>,
    settings: Res<Settings>,
    player: SpellOwner,
    pointer: Res<Pointer>,
    targets: Targets,
    mut selection: ResMut<Selection>,
    mut aiming: ResMut<Aiming>,
    mut commands: MessageWriter<PlayerCommand>,
    mut notices: MessageWriter<Notice>,
) {
    let (
        inventory,
        cooldowns,
        mana,
        statuses,
        shove,
        is_dead,
        is_shielded,
        is_in_battle,
        is_riding,
    ) = *player;
    if is_dead || keys.just_pressed(KeyCode::Escape) {
        aiming.0 = None;
        return;
    }
    if keys.just_pressed(KeyCode::KeyS) {
        aiming.0 = None;
        commands.write(PlayerCommand::Stop);
    } else if keys.just_pressed(KeyCode::Space) {
        let selected = selection.0.filter(|&unit| {
            let Ok((other, ..)) = targets.characters.get(unit) else {
                return false;
            };
            targets
                .player
                .single()
                .is_ok_and(|me| side_of(me.into(), other.into()) == Side::Hostile)
        });
        if let Some(enemy) = selected.or(pointer.nearest_enemy) {
            aiming.0 = None;
            selection.0 = Some(enemy);
            commands.write(PlayerCommand::Attack(enemy));
        } else {
            notices.write(Notice("Nessun nemico da attaccare"));
        }
    }
    for (code, key) in KEYS {
        let spell = inventory.spell(key, is_riding);
        if keys.just_pressed(code) {
            let Some(spell) = spell else {
                notices.write(Notice(if is_riding {
                    "Smonta per usare le tue spell"
                } else {
                    "Nessun oggetto per questa spell"
                }));
                continue;
            };
            let starts_now =
                settings.cast_mode == CastMode::Click || spell.def().targeting == Targeting::Caster;
            let mut ready = cast::check(spell, cooldowns, Some(mana), statuses, shove);
            if ready == Err(Refusal::Cooldown) && cooldowns.remaining(spell) <= CAST_BUFFER {
                // Ignore only the cooldown, not the mana check that follows it.
                ready = cast::check(spell, &Cooldowns::default(), Some(mana), statuses, shove);
            }
            if is_shielded && is_in_battle {
                notices.write(Notice("Esci dalla base per lanciare le spell"));
            } else if let Err(reason) = ready {
                notices.write(Notice(reason.text()));
            } else if starts_now {
                aiming.0 = None;
                cast(spell, &pointer, &mut commands, &mut notices);
            } else {
                aiming.0 = Some(spell);
            }
        }
        // Both can happen in the same frame, when the key is only tapped.
        if keys.just_released(code)
            && settings.cast_mode == CastMode::Release
            && let Some(spell) = spell
            && aiming.0 == Some(spell)
        {
            aiming.0 = None;
            cast(spell, &pointer, &mut commands, &mut notices);
        }
    }
    // The equipment, or the saddle, can change while a spell is being aimed.
    if aiming
        .0
        .is_some_and(|spell| !inventory.knows(spell, is_riding))
    {
        aiming.0 = None;
    }
}

type MountOwner<'w, 's> = Single<
    'w,
    's,
    (
        &'static Inventory,
        &'static Statuses,
        Has<Riding>,
        Has<Calling>,
        Has<InCombat>,
        Has<Casting>,
        Has<Channeling>,
    ),
    (With<LocalPlayer>, Without<Dead>),
>;

/// The rules decide what the key does: here they only find an explanation.
fn use_mount(
    keys: Res<ButtonInput<KeyCode>>,
    player: MountOwner,
    mut aiming: ResMut<Aiming>,
    mut commands: MessageWriter<PlayerCommand>,
    mut notices: MessageWriter<Notice>,
) {
    if !keys.just_pressed(KeyCode::KeyA) {
        return;
    }
    let (inventory, statuses, is_riding, is_calling, is_fighting, is_casting, is_channeling) =
        *player;
    if !is_riding && !is_calling {
        let problem = if inventory.mount().is_none() {
            Some("Nessuna cavalcatura equipaggiata")
        } else if is_fighting {
            Some("Non puoi salire in combattimento")
        } else if statuses.is_stunned() {
            Some("Sei stordito")
        } else if is_casting || is_channeling {
            Some("Stai lanciando una spell")
        } else {
            None
        };
        if let Some(problem) = problem {
            notices.write(Notice(problem));
            return;
        }
    }
    aiming.0 = None;
    commands.write(PlayerCommand::Mount);
}

fn cast(
    spell: SpellId,
    pointer: &Pointer,
    commands: &mut MessageWriter<PlayerCommand>,
    notices: &mut MessageWriter<Notice>,
) {
    match pointer.aim(spell) {
        Ok(aim) => {
            commands.write(PlayerCommand::Cast { spell, aim });
        }
        Err(notice) => {
            notices.write(notice);
        }
    }
}

/// Up is closer, down is farther.
fn use_wheel(
    scroll: Res<AccumulatedMouseScroll>,
    pointer: Res<Pointer>,
    mut closeness: ResMut<Closeness>,
) {
    let turned = scroll.delta.y;
    if turned == 0.0 || pointer.is_on_interface {
        return;
    }
    closeness.add(match scroll.unit {
        // A slow notch is worth only a tenth of a line on macOS, a fast one many.
        MouseScrollUnit::Line if cfg!(target_os = "macos") => turned.signum(),
        MouseScrollUnit::Line => turned.clamp(-1.0, 1.0),
        MouseScrollUnit::Pixel => turned / SWIPE,
    });
}

#[derive(Default)]
struct Held {
    since: f32,
    first_click: Option<(Entity, f64)>,
    /// The button went down to walk, not to cancel a spell or on something.
    is_walking: bool,
}

fn use_mouse(
    time: Res<Time>,
    real: Res<Time<Real>>,
    settings: Res<Settings>,
    buttons: Res<ButtonInput<MouseButton>>,
    pointer: Res<Pointer>,
    chest: Res<Chest>,
    player: Single<(Has<Dead>, Has<AtChest>), With<LocalPlayer>>,
    mut aiming: ResMut<Aiming>,
    mut selection: ResMut<Selection>,
    mut held: Local<Held>,
    mut commands: MessageWriter<PlayerCommand>,
    mut notices: MessageWriter<Notice>,
    mut clicks: MessageWriter<Clicked>,
) {
    let (is_dead, is_at_chest) = *player;
    if is_dead || !buttons.pressed(MouseButton::Right) {
        held.is_walking = false;
    }
    if is_dead {
        return;
    }
    let Some(ground) = pointer.ground else {
        return;
    };
    let is_blocked = pointer.is_on_interface;
    let left = buttons.just_pressed(MouseButton::Left) && !is_blocked;
    let right = buttons.just_pressed(MouseButton::Right) && !is_blocked;
    let previous = if buttons.just_pressed(MouseButton::Left) || right {
        held.first_click.take()
    } else {
        None
    };

    if let Some(spell) = aiming.0 {
        if right {
            aiming.0 = None;
            return;
        }
        if left {
            let is_aimed = pointer.aim(spell).is_ok();
            cast(spell, &pointer, &mut commands, &mut notices);
            if is_aimed {
                aiming.0 = None;
            }
            return;
        }
    } else if left || right {
        if let Some(item) = pointer.item {
            commands.write(PlayerCommand::PickUp(item));
        } else if pointer.is_on_chest {
            if chest.is_unlocked || is_at_chest {
                commands.write(PlayerCommand::OpenChest);
            } else {
                notices.write(Notice("La cassa si apre solo quando il drago è sconfitto"));
            }
        } else if left {
            // On the empty ground nobody is selected any more.
            selection.0 = pointer.character;
            if let Some(enemy) = pointer
                .enemy
                .filter(|unit| Some(*unit) == pointer.character)
            {
                let now = real.elapsed_secs_f64();
                let double =
                    previous.is_some_and(|(first, at)| first == enemy && now - at <= DOUBLE_CLICK);
                if settings.attacks_on_first_click || double {
                    held.is_walking = false;
                    commands.write(PlayerCommand::Attack(enemy));
                } else {
                    held.first_click = Some((enemy, now));
                }
            }
        } else if let Some(enemy) = pointer.enemy {
            selection.0 = Some(enemy);
            commands.write(PlayerCommand::Attack(enemy));
        } else {
            held.is_walking = true;
            held.since = 0.0;
            clicks.write(Clicked(ground));
            commands.write(PlayerCommand::MoveTo(ground));
        }
        return;
    }

    // Goes on while a spell is being aimed, so that the character never freezes.
    if held.is_walking {
        held.since += time.delta_secs();
        if held.since >= REPEAT {
            held.since = 0.0;
            commands.write(PlayerCommand::KeepMoving(ground));
        }
    }
}
