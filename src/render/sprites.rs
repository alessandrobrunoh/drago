//! Characters, chest and items on the ground: which frame to show and where.

use std::ops::Range;

use bevy::{prelude::*, sprite::Anchor};

use super::{
    DrawSet, Drawn, Glide,
    atlas::{Atlas, Frame, Sheet, item_icon, set_color, set_frame},
    frames, snapped,
};
use crate::{
    actors::{ActorKind, Facing, Position},
    combat::{
        cast::{Casting, CombatEvent},
        damage::{Dead, Health, Shielded},
        definition::Look,
        spells::SpellId,
        status::Statuses,
    },
    items::{
        chest::{AtChest, Chest},
        drops::GroundItem,
        inventory::Held,
    },
    state::AppState,
    world::{
        grid::Map,
        iso::{LAYER_SHADOW, depth},
    },
};

/// Seconds for each frame after the spell has been released.
const STRIKE_FRAME: f32 = 0.09;
/// Shortest time a character holds the final pose of a spell.
const STRIKE_HOLD: f32 = 0.3;
const IDLE_FRAME: f32 = 0.22;
const FLASH: f32 = 0.09;
const BAR_WIDTH: f32 = 24.0;

/// Frames of each animation inside the strip of a character.
struct Clips {
    idle: Range<usize>,
    walk: Range<usize>,
    death: Range<usize>,
    /// Where the frames seen from the back start in the same strip.
    view: usize,
    /// Tiles walked in one cycle of steps.
    stride: f32,
    death_time: f32,
}

fn clips(kind: ActorKind) -> Clips {
    match kind {
        ActorKind::Dragon => Clips {
            idle: 0..4,
            walk: 4..8,
            death: 23..31,
            view: 0,
            stride: 2.4,
            death_time: 1.2,
        },
        _ => Clips {
            idle: 0..4,
            walk: 4..12,
            death: 24..30,
            view: 30,
            stride: 1.7,
            death_time: 0.6,
        },
    }
}

fn spell_clip(kind: ActorKind, spell: SpellId) -> Range<usize> {
    match (kind, spell) {
        (ActorKind::Dragon, SpellId::Claw) => 8..13,
        (ActorKind::Dragon, SpellId::TailSweep) => 18..23,
        (ActorKind::Dragon, _) => 13..18,
        // The spear is pointed forward to breathe fire.
        (_, SpellId::FireBreath) => 12..18,
        _ => match spell.def().look {
            Look::Slash | Look::Arrow => 12..18,
            _ => 18..24,
        },
    }
}

/// What the drawing remembers about a character.
#[derive(Component, Debug, Default)]
pub struct Visual {
    is_back: bool,
    flip_x: bool,
    frame: usize,
    /// Steps walked, as a part of the cycle.
    walked: f32,
    last: Vec2,
    since_step: f32,
    clock: f32,
    /// Last spell released and the time since then.
    strike: Option<(SpellId, f32)>,
    flash: f32,
    since_death: f32,
}

#[derive(Component)]
struct Shadow;
#[derive(Component)]
struct WeaponSprite;
#[derive(Component)]
struct Bar;
#[derive(Component)]
struct BarFill;
#[derive(Component)]
struct Stars;
#[derive(Component)]
struct ChestSprite;

pub struct SpritesPlugin;

impl Plugin for SpritesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Playing), spawn_chest)
            .add_systems(
                Update,
                (
                    (dress_characters, dress_items).in_set(DrawSet::Dress),
                    (
                        read_events,
                        animate,
                        place_shadows,
                        show_weapon,
                        update_bars,
                        update_stars,
                        update_chest,
                        float_items,
                    )
                        .chain()
                        .in_set(DrawSet::Place)
                        .after(super::follow_player),
                ),
            );
    }
}

/// Height of a character, to place what floats over its head.
pub fn height(kind: ActorKind) -> f32 {
    match kind {
        ActorKind::Dragon => 92.0,
        _ => 44.0,
    }
}

/// The dragon has one strip for each view, the others a single one for both.
fn frame_of(kind: ActorKind, is_back: bool, index: usize) -> &'static Frame {
    match kind {
        ActorKind::Dragon => &frames::DRAGON[usize::from(is_back)][index],
        _ => &frames::BODIES[kind as usize][index],
    }
}

fn dress_characters(
    mut commands: Commands,
    atlas: Res<Atlas>,
    characters: Query<(Entity, &ActorKind, &Position), Without<Visual>>,
) {
    for (entity, &kind, position) in &characters {
        let is_dragon = kind == ActorKind::Dragon;
        let (sheet, shadow) = if is_dragon {
            (Sheet::Dragon, &frames::SHADOW_DRAGON[0][0])
        } else {
            (Sheet::Characters, &frames::SHADOW_SMALL[0][0])
        };
        commands
            .entity(entity)
            .insert((
                Visual {
                    last: position.0,
                    ..default()
                },
                Glide::still(position.0),
                Drawn(position.0),
                atlas.sprite(sheet, frame_of(kind, false, 0)),
                Transform::from_translation(snapped(position.0).extend(depth(position.0))),
            ))
            .with_children(|parts| {
                parts.spawn((Shadow, atlas.sprite(Sheet::Environment, shadow)));
                parts.spawn((
                    Stars,
                    atlas.sprite(Sheet::Effects, &frames::STARS[0][0]),
                    Transform::from_xyz(0.0, height(kind) + 2.0, 0.03),
                    Visibility::Hidden,
                ));
                if kind == ActorKind::Player {
                    parts.spawn((
                        WeaponSprite,
                        atlas.sprite(Sheet::Characters, &frames::WEAPONS[0][0]),
                        Transform::from_xyz(0.0, 0.0, 0.01),
                    ));
                }
                if !is_dragon {
                    spawn_bar(parts, kind);
                }
            });
    }
}

fn spawn_bar(parts: &mut ChildSpawnerCommands, kind: ActorKind) {
    let color = if kind == ActorKind::Player {
        Color::srgb_u8(99, 199, 77)
    } else {
        Color::srgb_u8(228, 59, 68)
    };
    let block = |color: Color, size: Vec2| Sprite {
        color,
        custom_size: Some(size),
        ..default()
    };
    parts
        .spawn((
            Bar,
            block(Color::srgb_u8(24, 20, 37), Vec2::new(BAR_WIDTH + 2.0, 5.0)),
            Transform::from_xyz(0.0, height(kind) + 6.5, 0.02),
            Visibility::Hidden,
        ))
        .with_child((
            BarFill,
            block(color, Vec2::new(BAR_WIDTH, 3.0)),
            Anchor::CENTER_LEFT,
            Transform::from_xyz(-BAR_WIDTH / 2.0, 0.0, 0.01),
        ));
}

fn read_events(mut events: MessageReader<CombatEvent>, mut visuals: Query<&mut Visual>) {
    for event in events.read() {
        match *event {
            CombatEvent::Released { caster, spell } => {
                if let Ok(mut visual) = visuals.get_mut(caster) {
                    visual.strike = Some((spell, 0.0));
                }
            }
            CombatEvent::Damaged { target, .. } => {
                if let Ok(mut visual) = visuals.get_mut(target) {
                    visual.flash = FLASH;
                }
            }
            _ => {}
        }
    }
}

type Animated<'w, 's> = Query<
    'w,
    's,
    (
        &'static ActorKind,
        &'static Drawn,
        &'static Facing,
        &'static mut Visual,
        &'static mut Sprite,
        &'static mut Anchor,
        &'static mut Transform,
        Option<&'static Casting>,
        Has<Dead>,
        Has<Shielded>,
    ),
>;

fn animate(time: Res<Time>, mut characters: Animated) {
    let seconds = time.delta_secs();
    for (
        kind,
        drawn,
        facing,
        mut visual,
        mut sprite,
        mut anchor,
        mut transform,
        casting,
        dead,
        shielded,
    ) in &mut characters
    {
        transform.translation = snapped(drawn.0).extend(depth(drawn.0));
        visual.turn(facing.0);
        let index = visual.advance(*kind, drawn.0, casting, dead, seconds);
        visual.frame = index + if visual.is_back { clips(*kind).view } else { 0 };
        let frame = frame_of(*kind, visual.is_back, visual.frame);
        set_frame(&mut sprite, &mut anchor, frame, visual.flip_x);

        // A blow lights the whole sprite up for an instant.
        let light = if visual.flash > 0.0 { 3.5 } else { 1.0 };
        let shade = if shielded { 0.78 } else { 1.0 };
        let fade = (visual.since_death - clips(*kind).death_time - 0.05).max(0.0) * 4.0;
        let alpha = if *kind == ActorKind::Player {
            1.0
        } else {
            (1.0 - fade).max(0.0)
        };
        let light = light * shade;
        let color = LinearRgba::new(light, light, light, alpha);
        set_color(&mut sprite, color.into());
    }
}

impl Visual {
    /// Four views: two drawn and two mirrored.
    fn turn(&mut self, facing: Vec2) {
        let across = facing.x - facing.y;
        let down = facing.x + facing.y;
        // Near the border between two views the character keeps the current one.
        if across.abs() > 0.12 {
            self.flip_x = across < 0.0;
        }
        if down.abs() > 0.12 {
            self.is_back = down < 0.0;
        }
    }

    /// Moves the clocks forward and returns the frame to show.
    fn advance(
        &mut self,
        kind: ActorKind,
        at: Vec2,
        casting: Option<&Casting>,
        dead: bool,
        seconds: f32,
    ) -> usize {
        let clips = clips(kind);
        self.clock += seconds;
        self.flash -= seconds;
        let moved = at.distance(self.last);
        self.last = at;
        self.walked = (self.walked + moved / clips.stride).fract();
        self.since_step = if moved > 0.001 {
            0.0
        } else {
            self.since_step + seconds
        };

        if dead {
            self.since_death += seconds;
            self.strike = None;
            let part = (self.since_death / clips.death_time).min(0.999);
            return clips.death.start + (part * clips.death.len() as f32) as usize;
        }
        self.since_death = 0.0;

        if let Some(casting) = casting {
            self.strike = None;
            let clip = spell_clip(kind, casting.spell);
            let windup = windup(&clip);
            let index = (casting.progress() * windup as f32) as usize;
            return clip.start + index.min(windup - 1);
        }
        let is_walking = self.since_step < 0.06;
        if let Some((spell, since)) = &mut self.strike {
            *since += seconds;
            let clip = spell_clip(kind, *spell);
            let windup = windup(&clip);
            let hold = spell.def().duration().max(STRIKE_HOLD);
            // Walking away shows the steps, even if the spell goes on alone.
            if *since < hold && !(is_walking && *since > 0.1) {
                let index = windup + (*since / STRIKE_FRAME) as usize;
                return clip.start + index.min(clip.len() - 1);
            }
            self.strike = None;
        }
        if is_walking {
            clips.walk.start + (self.walked * clips.walk.len() as f32) as usize
        } else {
            clips.idle.start + (self.clock / IDLE_FRAME) as usize % clips.idle.len()
        }
    }
}

/// Frames before the spell is released.
fn windup(clip: &Range<usize>) -> usize {
    clip.len().div_ceil(2)
}

/// Shadows lie under everything, whatever the depth of their owner.
fn place_shadows(
    owners: Query<&Transform, Without<Shadow>>,
    mut shadows: Query<(&ChildOf, &mut Transform), With<Shadow>>,
) {
    for (owner, mut transform) in &mut shadows {
        if let Ok(parent) = owners.get(owner.parent()) {
            transform.translation.z = LAYER_SHADOW - parent.translation.z;
        }
    }
}

/// The weapon is a second sprite with the same frames as the body.
fn show_weapon(
    owners: Query<(&Visual, &Sprite, &Held), Without<WeaponSprite>>,
    mut weapons: Query<(&ChildOf, &mut Sprite, &mut Anchor, &mut Visibility), With<WeaponSprite>>,
) {
    for (owner, mut sprite, mut anchor, mut visibility) in &mut weapons {
        let Ok((visual, body, &Held(Some(item)))) = owners.get(owner.parent()) else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        let frame = &frames::WEAPONS[item as usize][visual.frame];
        set_frame(&mut sprite, &mut anchor, frame, visual.flip_x);
        set_color(&mut sprite, body.color);
    }
}

fn update_bars(
    owners: Query<(&Health, Has<Dead>, &Children)>,
    mut bars: Query<(&mut Visibility, &Children), With<Bar>>,
    mut fills: Query<&mut Sprite, With<BarFill>>,
) {
    for (health, dead, parts) in &owners {
        for part in parts {
            let Ok((mut visibility, inner)) = bars.get_mut(*part) else {
                continue;
            };
            let is_shown = !dead && health.current < health.max;
            visibility.set_if_neq(if is_shown {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
            for fill in inner {
                if let Ok(mut sprite) = fills.get_mut(*fill) {
                    let width = (health.fraction() * BAR_WIDTH).ceil();
                    let size = Some(Vec2::new(width, 3.0));
                    if sprite.custom_size != size {
                        sprite.custom_size = size;
                    }
                }
            }
        }
    }
}

fn update_stars(
    time: Res<Time>,
    owners: Query<(&Statuses, Has<Dead>)>,
    mut stars: Query<(&ChildOf, &mut Visibility, &mut Sprite, &mut Anchor), With<Stars>>,
) {
    let index = (time.elapsed_secs() * 8.0) as usize % 4;
    for (owner, mut visibility, mut sprite, mut anchor) in &mut stars {
        let is_shown = owners
            .get(owner.parent())
            .is_ok_and(|(statuses, dead)| statuses.is_stunned() && !dead);
        visibility.set_if_neq(if is_shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        set_frame(&mut sprite, &mut anchor, &frames::STARS[0][index], false);
    }
}

fn spawn_chest(mut commands: Commands, atlas: Res<Atlas>, map: Res<Map>) {
    let at = map.arena.chest;
    commands
        .spawn((
            ChestSprite,
            atlas.sprite(Sheet::Environment, &frames::CHEST[0][0]),
            Transform::from_translation(snapped(at).extend(depth(at))),
            DespawnOnExit(AppState::Playing),
        ))
        .with_child((
            Shadow,
            atlas.sprite(Sheet::Environment, &frames::SHADOW_MEDIUM[0][0]),
        ));
}

fn update_chest(
    chest: Res<Chest>,
    looters: Query<(), With<AtChest>>,
    sprite: Single<(&mut Sprite, &mut Anchor), With<ChestSprite>>,
) {
    let (mut sprite, mut anchor) = sprite.into_inner();
    let is_open = chest.is_unlocked || !looters.is_empty();
    let frame = &frames::CHEST[0][usize::from(is_open)];
    set_frame(&mut sprite, &mut anchor, frame, false);
}

fn dress_items(
    mut commands: Commands,
    atlas: Res<Atlas>,
    items: Query<(Entity, &GroundItem, &Position), Without<Sprite>>,
) {
    for (entity, item, position) in &items {
        let (sprite, _) = atlas.sprite(Sheet::Effects, item_icon(item.0.id));
        commands
            .entity(entity)
            .insert((
                sprite,
                Anchor::BOTTOM_CENTER,
                Transform::from_translation(snapped(position.0).extend(depth(position.0))),
            ))
            .with_child((
                Shadow,
                atlas.sprite(Sheet::Environment, &frames::SHADOW_SMALL[0][0]),
            ));
    }
}

fn float_items(time: Res<Time>, mut items: Query<(&Position, &mut Transform), With<GroundItem>>) {
    let lift = ((time.elapsed_secs() * 3.0).sin() * 2.0 + 3.0).round();
    for (position, mut transform) in &mut items {
        transform.translation.y = snapped(position.0).y + lift;
    }
}
