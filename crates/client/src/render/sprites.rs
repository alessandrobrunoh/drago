//! Characters, chest and items on the ground: which frame to show and where.

use std::{
    f32::consts::{FRAC_PI_4, PI, TAU},
    ops::Range,
};

use bevy::{prelude::*, sprite::Anchor};

use super::{
    DrawSet, Drawn, Focus, Glide, Zoom,
    atlas::{Atlas, Frame, Sheet, item_icon, set_color, set_frame},
    effects::flight_time,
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
    input::Pointer,
    items::{
        chest::{AtChest, Chest},
        drops::GroundItem,
        inventory::Held,
    },
    online::LocalPlayer,
    state::AppState,
    world::{
        grid::Map,
        iso::{LAYER_SHADOW, depth, to_screen},
    },
};

/// Seconds for each frame after the spell has been released.
const STRIKE_FRAME: f32 = 0.06;
/// Shortest time a character holds the final pose of a spell.
const STRIKE_HOLD: f32 = 0.26;
const IDLE_FRAME: f32 = 0.17;
const BREATH_FRAME: f32 = 0.09;
/// How long a blow shows on whoever takes it.
const FLASH: f32 = 0.08;
const HURT: f32 = 0.18;
/// A blow freezes for an instant who gives it and who takes it.
const HIT_STOP: f32 = 0.05;
/// Turning speed, in radians per second.
const TURN: f32 = 18.0;
/// Turns per second of a whirlwind.
const SPIN: f32 = 2.5;
const CHEST_TIME: f32 = 0.4;
const BAR_WIDTH: f32 = 20.0;

/// Frames of each animation inside the strip of a character, for one direction.
struct Clips {
    idle: Range<usize>,
    walk: Range<usize>,
    hurt: Range<usize>,
    death: Range<usize>,
    /// Tiles walked in one cycle of steps.
    stride: f32,
    death_time: f32,
}

/// Frames of a character in each of the five directions of its strip.
const VIEW: usize = 49;

fn clips(kind: ActorKind) -> Clips {
    match kind {
        ActorKind::Dragon => Clips {
            idle: 0..6,
            walk: 6..14,
            hurt: 0..0,
            death: 45..55,
            stride: 2.6,
            death_time: 1.3,
        },
        _ => Clips {
            idle: 0..6,
            walk: 6..14,
            hurt: 40..42,
            death: 42..49,
            stride: 1.8,
            death_time: 0.55,
        },
    }
}

/// How a character moves while it casts a spell.
struct Strike {
    frames: Range<usize>,
    /// Frames before the blow.
    windup: usize,
    /// Last frames, repeated until the spell ends.
    looped: usize,
}

fn strike(kind: ActorKind, spell: SpellId) -> Strike {
    let strike = |frames, windup, looped| Strike {
        frames,
        windup,
        looped,
    };
    match (kind, spell) {
        (ActorKind::Dragon, SpellId::Claw) => strike(14..21, 4, 1),
        (ActorKind::Dragon, SpellId::FireBreath) => strike(21..30, 5, 3),
        (ActorKind::Dragon, SpellId::TailSweep) => strike(30..38, 4, 1),
        (ActorKind::Dragon, _) => strike(38..45, 3, 1),
        // The spear is pointed forward to breathe fire.
        (_, SpellId::FireBreath) => strike(21..27, 3, 2),
        (_, SpellId::Whirlwind) => strike(14..21, 3, 4),
        _ => match spell.def().look {
            Look::Slash => strike(14..21, 3, 1),
            Look::Arrow => strike(27..33, 4, 1),
            _ => strike(33..40, 4, 1),
        },
    }
}

/// A step on the ground, to raise some dust and to be heard.
#[derive(Message, Clone, Copy, Debug)]
pub struct Footstep {
    pub at: Vec2,
    pub kind: ActorKind,
}

/// A blow that will be seen when its arrow arrives.
#[derive(Clone, Copy, Debug)]
struct Blow {
    delay: f32,
    push: Vec2,
}

/// What the drawing remembers about a character.
#[derive(Component, Debug)]
pub struct Visual {
    /// Angle on the ground, which follows the real one smoothly.
    heading: f32,
    sector: usize,
    frame: usize,
    /// Steps walked, as a part of the cycle.
    walked: f32,
    last: Vec2,
    since_step: f32,
    clock: f32,
    /// Last spell released and the time since then.
    strike: Option<(SpellId, f32)>,
    blow: Option<Blow>,
    flash: f32,
    hurt: f32,
    freeze: f32,
    /// Shift on the screen after a blow, in art pixels.
    push: Vec2,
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
/// Glow around the feet of who has a status.
#[derive(Component)]
struct Aura;
/// How open the lid is, from 0 to 1.
#[derive(Component)]
struct ChestSprite(f32);

pub struct SpritesPlugin;

impl Plugin for SpritesPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Footstep>()
            .add_systems(OnEnter(AppState::Playing), spawn_chest)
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
                        update_auras,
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
        ActorKind::Dragon => 72.0,
        _ => 34.0,
    }
}

/// Strip and mirroring for each eighth of a turn, from the ground's X axis.
fn view(sector: usize) -> (usize, bool) {
    const VIEWS: [(usize, bool); 8] = [
        (1, false),
        (0, false),
        (1, true),
        (2, true),
        (3, true),
        (4, false),
        (3, false),
        (2, false),
    ];
    VIEWS[sector % 8]
}

fn frame_of(kind: ActorKind, view: usize, index: usize) -> &'static Frame {
    match frames::body(kind) {
        Some(strip) => &strip[view * VIEW + index],
        None => &frames::DRAGON[view][index],
    }
}

fn dress_characters(
    mut commands: Commands,
    atlas: Res<Atlas>,
    characters: Query<(Entity, &ActorKind, &Position, &Facing), Without<Visual>>,
) {
    for (entity, &kind, position, facing) in &characters {
        let is_dragon = kind == ActorKind::Dragon;
        let (sheet, shadow) = if is_dragon {
            (Sheet::Dragon, &frames::SHADOW_DRAGON[0][0])
        } else {
            (Sheet::Characters, &frames::SHADOW_SMALL[0][0])
        };
        commands
            .entity(entity)
            .insert((
                Visual::new(position.0, facing.0),
                Glide::still(position.0),
                Drawn(position.0),
                atlas.sprite(sheet, frame_of(kind, 0, 0)),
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
                    parts.spawn((
                        Aura,
                        atlas.sprite(Sheet::Effects, &frames::AURAS[0][0]),
                        Transform::from_xyz(0.0, 0.0, -0.01),
                        Visibility::Hidden,
                    ));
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
            block(Color::srgb_u8(24, 20, 37), Vec2::new(BAR_WIDTH + 2.0, 4.0)),
            Transform::from_xyz(0.0, height(kind) + 5.0, 0.02),
            Visibility::Hidden,
        ))
        .with_child((
            BarFill,
            block(color, Vec2::new(BAR_WIDTH, 2.0)),
            Anchor::CENTER_LEFT,
            Transform::from_xyz(-BAR_WIDTH / 2.0, 0.0, 0.01),
        ));
}

fn read_events(
    mut events: MessageReader<CombatEvent>,
    mut characters: Query<(&mut Visual, &Drawn, &ActorKind)>,
) {
    for event in events.read() {
        match *event {
            CombatEvent::Released { caster, spell } => {
                if let Ok((mut visual, _, kind)) = characters.get_mut(caster) {
                    visual.strike = Some((spell, 0.0));
                    // A small lunge gives weight to blows with a weapon.
                    let is_close = spell.def().look == Look::Slash;
                    if is_close && *kind != ActorKind::Dragon && spell != SpellId::Whirlwind {
                        let way = to_screen(Vec2::from_angle(visual.heading));
                        visual.push = way.normalize_or_zero() * 4.0;
                    }
                }
            }
            CombatEvent::Damaged {
                source,
                spell,
                target,
                ..
            } => {
                let Ok((mut attacker, from, _)) = characters.get_mut(source) else {
                    continue;
                };
                let from = to_screen(from.0);
                if spell.def().look == Look::Slash {
                    attacker.freeze = HIT_STOP;
                }
                if let Ok((mut visual, at, kind)) = characters.get_mut(target) {
                    let to = to_screen(at.0);
                    let force = if *kind == ActorKind::Dragon { 1.0 } else { 4.0 };
                    visual.blow = Some(Blow {
                        delay: flight_time(spell, from, to),
                        push: (to - from).normalize_or_zero() * force,
                    });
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
        Entity,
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
        Has<LocalPlayer>,
    ),
>;

fn animate(
    time: Res<Time>,
    zoom: Res<Zoom>,
    focus: Res<Focus>,
    pointer: Res<Pointer>,
    mut characters: Animated,
    mut footsteps: MessageWriter<Footstep>,
) {
    let seconds = time.delta_secs();
    for (
        entity,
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
        is_me,
    ) in &mut characters
    {
        let old_step = (visual.walked * 2.0) as usize;
        visual.frame = visual.advance(*kind, drawn.0, casting, dead, seconds);
        visual.turn(facing.0, seconds);
        if (visual.walked * 2.0) as usize != old_step && !dead {
            footsteps.write(Footstep {
                at: drawn.0,
                kind: *kind,
            });
        }

        let at = to_screen(drawn.0) + visual.push;
        let place = if is_me {
            // Measured from the camera, or the two roundings would make it tremble.
            zoom.fit(at - focus.exact) + focus.fitted
        } else {
            zoom.fit(at)
        };
        transform.translation = place.extend(depth(drawn.0));
        let (view, flip_x) = view(visual.sector);
        let frame = frame_of(*kind, view, visual.frame);
        set_frame(&mut sprite, &mut anchor, frame, flip_x);

        // A blow lights the whole sprite up for an instant.
        let light = if visual.flash > 0.0 {
            3.5
        } else if pointer.enemy == Some(entity) {
            1.4
        } else {
            1.0
        };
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
    fn new(at: Vec2, facing: Vec2) -> Self {
        let heading = facing.to_angle();
        Self {
            heading,
            sector: (heading / FRAC_PI_4).round().rem_euclid(8.0) as usize,
            frame: 0,
            walked: 0.0,
            last: at,
            since_step: 1.0,
            clock: 0.0,
            strike: None,
            blow: None,
            flash: 0.0,
            hurt: 0.0,
            freeze: 0.0,
            push: Vec2::ZERO,
            since_death: 0.0,
        }
    }

    /// Mouth of the dragon, or tip of the spear, from the feet on the screen.
    pub fn mouth(&self, kind: ActorKind) -> Vec2 {
        if kind != ActorKind::Dragon {
            let way = to_screen(Vec2::from_angle(self.heading));
            return way.normalize_or_zero() * 14.0 + Vec2::new(0.0, 14.0);
        }
        let (view, flip_x) = view(self.sector);
        let (x, y) = frames::DRAGON_MOUTH[view];
        let x = f32::from(x);
        Vec2::new(if flip_x { -x } else { x }, y.into())
    }

    /// Turns through the eight views instead of jumping to the new one.
    fn turn(&mut self, facing: Vec2, seconds: f32) {
        if let Some((SpellId::Whirlwind, _)) = self.strike {
            self.heading = (self.heading + SPIN * TAU * seconds).rem_euclid(TAU);
        } else {
            let away = turn_between(self.heading, facing.to_angle());
            self.heading += away.clamp(-TURN * seconds, TURN * seconds);
        }
        // Near the border between two views the character keeps the current one.
        let middle = self.sector as f32 * FRAC_PI_4;
        if turn_between(middle, self.heading).abs() > FRAC_PI_4 * 0.62 {
            self.sector = (self.heading / FRAC_PI_4).round().rem_euclid(8.0) as usize;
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
        self.take_blow(seconds);
        // The body stands still for the instant of the blow, the clocks with it.
        self.freeze -= seconds;
        let running = if self.freeze > 0.0 { 0.0 } else { seconds };

        let clips = clips(kind);
        self.clock += running;
        let moved = at.distance(self.last);
        self.last = at;
        if moved > 0.001 {
            self.since_step = 0.0;
            self.walked = (self.walked + moved / clips.stride).fract();
        } else {
            self.since_step += seconds;
            if self.since_step > 0.1 {
                // The next walk starts from a foot on the ground.
                self.walked = 0.0;
            }
        }

        if dead {
            self.since_death += seconds;
            self.strike = None;
            let part = (self.since_death / clips.death_time).min(0.999);
            return clips.death.start + (part * clips.death.len() as f32) as usize;
        }
        self.since_death = 0.0;

        let is_walking = self.since_step < 0.05;
        if let Some(casting) = casting {
            self.strike = None;
            return strike(kind, casting.spell).frame(casting.spell, casting.elapsed);
        }
        if let Some((spell, since)) = &mut self.strike {
            *since += running;
            let (spell, since) = (*spell, *since);
            let def = spell.def();
            let hold = def.duration().max(STRIKE_HOLD);
            // Walking away shows the steps, even if the spell goes on alone.
            let is_left = is_walking
                && spell != SpellId::Whirlwind
                && (def.is_instant() || since > STRIKE_FRAME * 2.0);
            if since < hold && !is_left {
                return strike(kind, spell).frame(spell, def.cast_time + since);
            }
            self.strike = None;
        }
        if is_walking {
            clips.walk.start + (self.walked * clips.walk.len() as f32) as usize
        } else if self.hurt > 0.0 && !clips.hurt.is_empty() {
            let part = 1.0 - self.hurt / HURT;
            let index = (part * clips.hurt.len() as f32) as usize;
            clips.hurt.start + index.min(clips.hurt.len() - 1)
        } else {
            clips.idle.start + (self.clock / IDLE_FRAME) as usize % clips.idle.len()
        }
    }

    fn take_blow(&mut self, seconds: f32) {
        self.flash -= seconds;
        self.hurt -= seconds;
        self.push *= (-16.0 * seconds).exp();
        if let Some(blow) = &mut self.blow {
            blow.delay -= seconds;
            if blow.delay <= 0.0 {
                self.push = blow.push;
                self.flash = FLASH;
                self.hurt = HURT;
                self.freeze = HIT_STOP;
                self.blow = None;
            }
        }
    }
}

/// Shortest turn from an angle to another.
fn turn_between(from: f32, to: f32) -> f32 {
    (to - from + PI).rem_euclid(TAU) - PI
}

impl Strike {
    /// Frame at some seconds from the start of the cast. The blow falls together
    /// with the first step of the spell.
    fn frame(&self, spell: SpellId, seconds: f32) -> usize {
        let def = spell.def();
        let blow = def.cast_time + def.steps.first().map_or(0.0, |step| step.at);
        if seconds < blow {
            let index = (seconds / blow * self.windup as f32) as usize;
            return self.frames.start + index.min(self.windup - 1);
        }
        let count = self.frames.len();
        let index = self.windup + ((seconds - blow) / STRIKE_FRAME) as usize;
        if index < count {
            return self.frames.start + index;
        }
        let shift = ((seconds - blow) / BREATH_FRAME) as usize % self.looped;
        self.frames.end - self.looped + shift
    }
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
        let owner = owners.get(owner.parent()).ok();
        let Some((visual, body, strip)) = owner.and_then(|(visual, body, held)| {
            let strip = held.0.and_then(frames::weapon)?;
            Some((visual, body, strip))
        }) else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        let (view, flip_x) = view(visual.sector);
        let frame = &strip[view * VIEW + visual.frame];
        set_frame(&mut sprite, &mut anchor, frame, flip_x);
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
            visibility.set_if_neq(shown(is_shown));
            for fill in inner {
                if let Ok(mut sprite) = fills.get_mut(*fill) {
                    let width = (health.fraction() * BAR_WIDTH).ceil();
                    let size = Some(Vec2::new(width, 2.0));
                    if sprite.custom_size != size {
                        sprite.custom_size = size;
                    }
                }
            }
        }
    }
}

fn shown(is_shown: bool) -> Visibility {
    if is_shown {
        Visibility::Inherited
    } else {
        Visibility::Hidden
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
        visibility.set_if_neq(shown(is_shown));
        set_frame(&mut sprite, &mut anchor, &frames::STARS[0][index], false);
    }
}

/// Row of [`frames::AURAS`] for what a character is going through.
fn aura(statuses: &Statuses) -> Option<usize> {
    const STONE: usize = 1;
    const RAGE: usize = 2;
    const FROST: usize = 3;
    const DARK: usize = 4;
    statuses.iter().find_map(|status| {
        let def = status.def;
        if def.taken < 0.0 {
            Some(STONE)
        } else if def.dealt > 0.0 || def.speed > 0.0 {
            Some(RAGE)
        } else if def.speed < 0.0 {
            Some(FROST)
        } else if def.taken > 0.0 {
            Some(DARK)
        } else {
            None
        }
    })
}

fn update_auras(
    time: Res<Time>,
    owners: Query<(&Statuses, Has<Dead>)>,
    mut auras: Query<(&ChildOf, &mut Visibility, &mut Sprite, &mut Anchor), With<Aura>>,
) {
    let index = (time.elapsed_secs() * 10.0) as usize % 6;
    for (owner, mut visibility, mut sprite, mut anchor) in &mut auras {
        let row = owners
            .get(owner.parent())
            .ok()
            .filter(|(_, dead)| !dead)
            .and_then(|(statuses, _)| aura(statuses));
        visibility.set_if_neq(shown(row.is_some()));
        if let Some(row) = row {
            set_frame(&mut sprite, &mut anchor, &frames::AURAS[row][index], false);
        }
    }
}

fn spawn_chest(mut commands: Commands, atlas: Res<Atlas>, map: Res<Map>) {
    let at = map.arena.chest;
    commands
        .spawn((
            ChestSprite(0.0),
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
    time: Res<Time>,
    chest: Res<Chest>,
    looters: Query<(), With<AtChest>>,
    sprite: Single<(&mut ChestSprite, &mut Sprite, &mut Anchor)>,
) {
    let (mut lid, mut sprite, mut anchor) = sprite.into_inner();
    let is_open = chest.is_unlocked || !looters.is_empty();
    let way = if is_open { 1.0 } else { -1.0 };
    lid.0 = (lid.0 + way * time.delta_secs() / CHEST_TIME).clamp(0.0, 1.0);
    let frames = &frames::CHEST[0];
    let index = (lid.0 * (frames.len() - 1) as f32).round() as usize;
    set_frame(&mut sprite, &mut anchor, &frames[index], false);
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

fn float_items(
    time: Res<Time>,
    zoom: Res<Zoom>,
    mut items: Query<(&Position, &mut Transform), With<GroundItem>>,
) {
    let lift = (time.elapsed_secs() * 3.0).sin() * 1.5 + 3.0;
    for (position, mut transform) in &mut items {
        let at = snapped(position.0) + Vec2::new(0.0, lift);
        transform.translation.y = zoom.fit(at).y;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn views_follow_the_direction_on_the_screen() {
        for sector in 0..8 {
            let way = to_screen(Vec2::from_angle(sector as f32 * FRAC_PI_4));
            let (view, flip_x) = view(sector);
            // Views go from the front to the back, the mirrored ones look left.
            assert_eq!(flip_x, way.x < -1.0, "{sector}");
            match view {
                0 | 1 => assert!(way.y < -1.0, "{sector}"),
                2 => assert!(way.y.abs() < 1.0, "{sector}"),
                _ => assert!(way.y > 1.0, "{sector}"),
            }
        }
    }

    #[test]
    fn a_turn_takes_the_short_way() {
        assert!((turn_between(0.1, TAU - 0.1) + 0.2).abs() < 1e-5);
        let mut visual = Visual::new(Vec2::ZERO, Vec2::X);
        for _ in 0..30 {
            visual.turn(Vec2::NEG_Y, 1.0 / 60.0);
        }
        assert_eq!(visual.sector, 6);
    }

    #[test]
    fn the_blow_is_shown_when_the_spell_hits() {
        for spell in SpellId::ALL {
            for kind in [ActorKind::Player, ActorKind::Dragon] {
                let def = spell.def();
                let strike = strike(kind, spell);
                let blow = def.cast_time + def.steps[0].at;
                let hit = strike.frames.start + strike.windup;
                assert_eq!(strike.frame(spell, blow + 0.001), hit, "{}", def.name);
                if !def.is_instant() {
                    assert_eq!(strike.frame(spell, 0.0), strike.frames.start);
                    assert_eq!(strike.frame(spell, blow - 0.001), hit - 1, "{}", def.name);
                }
                // Even much later it stays inside its own animation.
                assert!(strike.frames.contains(&strike.frame(spell, 60.0)));
            }
        }
    }
}
