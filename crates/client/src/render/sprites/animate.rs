//! Movement of the characters: steps, blows, wounds and deaths.

use std::f32::consts::{FRAC_PI_4, PI, TAU};

use bevy::{prelude::*, sprite::Anchor};
use drago_rules::gathering::Gathering;

use super::{
    Blow, Footstep, IDLE_FRAME,
    clips::{
        Act, Body, FULL_HOLD, Gesture, MOUNT_VIEW, STRIKE_FRAME, STRIKE_HOLD, attack, clips,
        gather, gather_act, strike, strike_act, strike_structure,
    },
    frame_of, is_big, look, sector, sheet_of, view,
};
use crate::{
    actors::{ActorKind, Facing, Position},
    combat::{
        cast::{Casting, Channeling, CombatEvent},
        damage::{Dead, Shielded},
        definition::{Look, Motion},
        effects::Cause,
        shove::Shove,
        spells::SpellId,
    },
    dungeons::masquerade::Guise,
    input::Pointer,
    items::inventory::Held,
    mounts::Riding,
    online::LocalPlayer,
    render::{
        Drawn, Focus, Glide, Zoom,
        atlas::{Atlas, Sheet, set_color, set_frame, set_sheet},
        dungeons::Unseen,
        frames,
        predict::Prediction,
        scene::{paint::Mood, people::Solid},
    },
    siege::Striking,
    world::{
        grid::Map,
        island::is_in_the_sky,
        iso::{haste, to_ground, to_screen},
    },
};

/// How long a blow shows on whoever takes it.
const FLASH: f32 = 0.08;

const HURT: f32 = 0.18;

/// A blow freezes for an instant who gives it and who takes it.
const HIT_STOP: f32 = 0.05;

/// Turning speed, in radians per second.
pub const TURN: f32 = 18.0;
/// The own character looks where it is told almost at once: half a turn in
/// 60 ms.
pub const OWN_TURN: f32 = 52.0;

/// What the drawing remembers about a character.
#[derive(Component, Debug)]
pub struct Visual {
    /// Angle on the ground, which follows the real one smoothly.
    heading: f32,
    pub(super) sector: usize,
    pub(super) frame: usize,
    body: Body,
    /// Steps walked, as a part of the cycle.
    walked: f32,
    last: Vec2,
    since_step: f32,
    clock: f32,
    /// Last spell released and the time since then.
    strike: Option<(SpellId, f32)>,
    attack: Option<(Look, f32)>,
    displaced: bool,
    flash: f32,
    hurt: f32,
    freeze: f32,
    /// Shift on the screen after a blow, in art pixels.
    push: Vec2,
    since_death: f32,
    /// How much of it has gone away after the death.
    gone: f32,
    /// Blows landed on the piece being gathered.
    blows: usize,
    /// What a body in three dimensions does.
    act: Act,
    /// Whether the mouse is on it.
    is_pointed: bool,
}

pub(super) fn read_events(
    map: Res<Map>,
    mut events: MessageReader<CombatEvent>,
    mut characters: Query<(&mut Visual, &Drawn, &ActorKind)>,
    mut positions: Query<(&Position, &mut Glide)>,
    weapons: Query<(Option<&Held>, Option<&Riding>)>,
) {
    for event in events.read() {
        match *event {
            CombatEvent::Released {
                caster,
                spell,
                rune,
            } => {
                if let Ok((mut visual, _, kind)) = characters.get_mut(caster) {
                    let def = spell.runic_def(rune);
                    if matches!(def.motion, Some(Motion::Blink { .. }))
                        && let Ok((position, mut glide)) = positions.get_mut(caster)
                    {
                        *glide = Glide::still(position.0);
                        visual.last = position.0;
                        visual.push = Vec2::ZERO;
                    }
                    visual.attack = None;
                    visual.strike = Some((spell, 0.0));
                    // A small lunge gives weight to blows with a weapon.
                    // The weapon decides, not the color that a rune gives.
                    let is_close = spell.def().look == Look::Slash;
                    if is_close && !is_big(*kind) && def.motion.is_none() {
                        let way = to_screen(Vec2::from_angle(visual.heading));
                        visual.push = way.normalize_or_zero() * 4.0;
                    }
                }
            }
            CombatEvent::Interrupted { caster, .. } => {
                if let Ok((mut visual, _, _)) = characters.get_mut(caster) {
                    visual.strike = None;
                }
            }
            CombatEvent::Attacked { source, .. } => {
                if let Ok((mut visual, _, kind)) = characters.get_mut(source) {
                    let (held, riding) = weapons.get(source).unwrap_or_default();
                    let look = super::attack_of(*kind, held, riding)
                        .map_or(Look::Slash, |attack| attack.look);
                    visual.strike = None;
                    visual.attack = Some((look, 0.0));
                }
            }
            CombatEvent::Damaged {
                source,
                cause,
                target,
                ..
            } => {
                let from = source.and_then(|source| {
                    let (mut attacker, from, _) = characters.get_mut(source).ok()?;
                    let close = match cause {
                        Cause::Spell(id) => id.def().look == Look::Slash,
                        Cause::Attack => matches!(attacker.attack, Some((Look::Slash, ..))),
                        _ => false,
                    };
                    if close {
                        attacker.freeze = HIT_STOP;
                    }
                    Some(map.to_screen(from.0))
                });
                if let Ok((mut visual, at, kind)) = characters.get_mut(target) {
                    let to = map.to_screen(at.0);
                    let force = if is_big(*kind) { 1.0 } else { 4.0 };
                    visual.push = (to - from.unwrap_or(to)).normalize_or_zero() * force;
                    visual.flash = FLASH;
                    visual.hurt = HURT;
                    visual.freeze = HIT_STOP;
                }
            }
            _ => {}
        }
    }
}

/// Fast shoves can cross the teleport threshold between server updates.
pub(super) fn glide_shoves(
    mut characters: Query<(&Position, &Drawn, &mut Glide, &Visual, Has<Shove>)>,
) {
    for (position, drawn, mut glide, visual, shoved) in &mut characters {
        if (shoved || visual.displaced) && glide.to != position.0 {
            glide.from = drawn.0;
            glide.to = position.0;
            glide.age = 0.0;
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
        (
            Option<&'static Casting>,
            Option<&'static Gathering>,
            Option<&'static Guise>,
            Option<&'static Striking>,
        ),
        Option<&'static Channeling>,
        Option<&'static Shove>,
        Has<Dead>,
        Has<Shielded>,
        Option<&'static Riding>,
        (Has<LocalPlayer>, Has<Unseen>, Has<Solid>),
    ),
>;

pub(super) fn animate(
    time: Res<Time>,
    (atlas, map): (Res<Atlas>, Res<Map>),
    (zoom, focus, prediction): (Res<Zoom>, Res<Focus>, Res<Prediction>),
    pointer: Res<Pointer>,
    mut characters: Animated,
    mut footsteps: MessageWriter<Footstep>,
    mut blows: MessageWriter<Blow>,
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
        (casting, gathering, guise, striking),
        channel,
        shove,
        dead,
        shielded,
        riding,
        (is_me, is_unseen, is_solid),
    ) in &mut characters
    {
        let displaced = shove.is_some() || visual.displaced;
        visual.displaced = shove.is_some();
        if displaced {
            visual.last = drawn.0;
            visual.since_step = 1.0;
            visual.push = Vec2::ZERO;
        }
        if shove.is_some_and(Shove::is_forced) {
            visual.attack = None;
            visual.strike = None;
            visual.hurt = HURT;
        }
        let (casting, channel) = if is_me {
            (prediction.casting(casting), prediction.channeling(channel))
        } else {
            (casting, channel)
        };
        if let Some(channel) = channel {
            visual.strike = Some((channel.spell, channel.elapsed));
        } else if visual
            .strike
            .is_some_and(|(id, _)| id.def().is_channelled())
        {
            visual.strike = None;
        }
        let old_step = (visual.walked * 2.0) as usize;
        let mounted = riding.and_then(|riding| frames::mount(riding.animal));
        let body = Body::of(*kind, mounted.is_some());
        let work = gathering.map(|gathering| (gather(gathering), gather_act(gathering)));
        let landed = work.map_or(0, |((_, landed), _)| landed);
        if let Some(gathering) = gathering.filter(|_| landed > visual.blows && !dead) {
            blows.write(Blow(gathering.at));
        }
        visual.blows = landed;
        visual.is_pointed = pointer.enemy == Some(entity);
        let work = work
            .map(|((frame, _), act)| (frame, act))
            .or_else(|| striking.map(|blow| (strike_structure(blow), strike_act(blow))));
        visual.frame = visual.advance(body, drawn.0, casting, work, dead, seconds);
        // The own character looks where it was told before the server says it.
        let predicted = prediction.facing().filter(|_| is_me);
        let rate = if is_me { OWN_TURN } else { TURN };
        visual.turn_at(rate, predicted.unwrap_or(facing.0), seconds);
        // The steps of who is hidden in the dark would tell where it is.
        let is_heard = !dead && !displaced && !is_unseen;
        if (visual.walked * 2.0) as usize != old_step && is_heard {
            footsteps.write(Footstep {
                at: drawn.0,
                kind: *kind,
                animal: riding.map(|riding| riding.animal),
            });
        }

        let at = map.to_screen(drawn.0) + visual.push;
        let place = if is_me {
            // Measured from the camera, or the two roundings would make it tremble.
            zoom.fit(at - focus.exact) + focus.fitted
        } else {
            zoom.fit(at)
        };
        transform.translation = place.extend(map.depth(drawn.0));
        let (view, flip_x) = view(visual.sector);
        let (sheet, frame) = match mounted {
            Some(strip) => (Sheet::Mounts, &strip[view * MOUNT_VIEW + visual.frame]),
            None => {
                let body = look(*kind, guise);
                (sheet_of(body), frame_of(body, view, visual.frame))
            }
        };
        set_sheet(&mut sprite, &atlas, sheet);
        set_frame(&mut sprite, &mut anchor, frame, flip_x);

        // A blow lights the whole sprite up for an instant.
        let light = if visual.flash > 0.0 {
            3.5
        } else if pointer.enemy == Some(entity) {
            1.4
        } else {
            1.0
        };
        // In the city everybody is protected: only its border tells it. Enemies
        // are only when they do not fight yet.
        let is_dimmed = shielded && (*kind != ActorKind::Player || is_in_the_sky(drawn.0));
        let shade = if is_dimmed { 0.78 } else { 1.0 };
        let fade = (visual.since_death - clips(body).death_time - 0.05).max(0.0) * 4.0;
        // A body falls for longer than its picture, and is gone when the rules take
        // it away.
        let fall = if is_big(*kind) { 2.6 } else { 0.65 };
        visual.gone = if *kind == ActorKind::Player {
            0.0
        } else {
            ((visual.since_death - fall) * 4.0).clamp(0.0, 1.0)
        };
        let alpha = if is_solid {
            // Its body is in the scene under this one.
            0.0
        } else if *kind == ActorKind::Player {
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
    pub(super) fn new(at: Vec2, facing: Vec2) -> Self {
        let heading = facing.to_angle();
        Self {
            heading,
            sector: sector(heading),
            frame: 0,
            body: Body::OnFoot,
            walked: 0.0,
            last: at,
            since_step: 1.0,
            clock: 0.0,
            strike: None,
            attack: None,
            displaced: false,
            flash: 0.0,
            hurt: 0.0,
            freeze: 0.0,
            push: Vec2::ZERO,
            since_death: 0.0,
            gone: 0.0,
            blows: 0,
            act: Act::Idle(0.0),
            is_pointed: false,
        }
    }

    pub fn act(&self) -> Act {
        self.act
    }

    /// Angle on the ground where it looks.
    pub fn heading(&self) -> f32 {
        self.heading
    }

    /// Shift on the ground after a blow.
    pub fn push_on_ground(&self) -> Vec2 {
        to_ground(self.push)
    }

    /// How a body in three dimensions looks for now.
    pub fn mood(&self) -> Mood {
        let flash = if self.flash > 0.0 {
            0.8
        } else if self.is_pointed {
            0.3
        } else {
            0.0
        };
        Mood {
            flash,
            clear: self.gone,
            ..default()
        }
    }

    /// Where fire comes out, from the feet on the screen: the mouth of the
    /// dragon or of its cub, or the tip of the weapon.
    pub fn mouth(&self) -> Vec2 {
        let (view, flip_x) = view(self.sector);
        let (x, y) = match self.body {
            Body::Dragon => frames::DRAGON_MOUTH[view],
            Body::Rider => frames::CUB_MOUTH[view],
            Body::OnFoot => {
                let way = to_screen(Vec2::from_angle(self.heading));
                return way.normalize_or_zero() * 14.0 + Vec2::new(0.0, 14.0);
            }
        };
        let x = f32::from(x);
        Vec2::new(if flip_x { -x } else { x }, y.into())
    }

    #[cfg(test)]
    pub(super) fn turn(&mut self, facing: Vec2, seconds: f32) {
        self.turn_at(TURN, facing, seconds);
    }

    /// Turns through the eight views instead of jumping to the new one.
    fn turn_at(&mut self, rate: f32, facing: Vec2, seconds: f32) {
        if let Some((SpellId::RunicDance, _)) = self.strike {
            let spin = 3.0 / SpellId::RunicDance.def().channel;
            self.heading = (self.heading + spin * TAU * seconds).rem_euclid(TAU);
            self.sector = shown_sector(self.heading, self.sector);
        } else {
            (self.heading, self.sector) =
                turn_towards(self.heading, self.sector, facing, rate, seconds);
        }
    }

    /// Moves the clocks forward and returns the frame to show. `work` is what
    /// who gathers does.
    fn advance(
        &mut self,
        body: Body,
        at: Vec2,
        casting: Option<&Casting>,
        work: Option<(usize, Act)>,
        dead: bool,
        seconds: f32,
    ) -> usize {
        let (frame, act) = self.next(body, at, casting, work, dead, seconds);
        self.act = act;
        frame
    }

    fn next(
        &mut self,
        body: Body,
        at: Vec2,
        casting: Option<&Casting>,
        work: Option<(usize, Act)>,
        dead: bool,
        seconds: f32,
    ) -> (usize, Act) {
        if self.body != body {
            self.body = body;
            // Their frames belong to the other body.
            self.strike = None;
            self.attack = None;
        }
        self.flash -= seconds;
        self.hurt -= seconds;
        self.push *= (-16.0 * seconds).exp();
        // The body stands still for the instant of the blow, the clocks with it.
        self.freeze -= seconds;
        let running = if self.freeze > 0.0 { 0.0 } else { seconds };

        let clips = clips(body);
        self.clock += running;
        // Legs keep the same rhythm in every direction.
        let moved = at.distance(self.last) / haste(at - self.last);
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
            self.attack = None;
            let part = (self.since_death / clips.death_time).min(0.999);
            let frame = clips.death.start + (part * clips.death.len() as f32) as usize;
            return (frame, Act::Dead(self.since_death));
        }
        self.since_death = 0.0;

        let is_walking = self.since_step < 0.05;
        // Who stands still has the time to end the movement.
        let rest = if is_walking { STRIKE_HOLD } else { FULL_HOLD };
        if let Some(casting) = casting {
            self.strike = None;
            self.attack = None;
            let frame = strike(body, casting.spell).frame(casting.spell, casting.elapsed);
            let kind = Gesture::of(casting.spell);
            let time = casting.spell.def().cast_time;
            let act = if casting.elapsed < time {
                let part = casting.elapsed / time;
                Act::Ready { kind, part }
            } else {
                let since = casting.elapsed - time;
                Act::Released { kind, since }
            };
            return (frame, act);
        }
        if let Some((look, since)) = &mut self.attack {
            *since += running;
            if *since < rest {
                let act = Act::Released {
                    kind: Gesture::Weapon,
                    since: *since,
                };
                return (attack(body, *look).released(*since), act);
            }
            self.attack = None;
        }
        if let Some((spell, since)) = &mut self.strike {
            if spell.def().is_channelled() {
                let act = Act::Held {
                    kind: Gesture::of(*spell),
                    since: *since,
                };
                return (strike(body, *spell).released(*since), act);
            }
            *since += running;
            let (spell, since) = (*spell, *since);
            let def = spell.def();
            let hold = match def.motion {
                Some(Motion::Dash { time, .. }) => time,
                _ if matches!(
                    spell,
                    SpellId::FireBreath | SpellId::Flame | SpellId::WingDust
                ) =>
                {
                    def.duration()
                }
                _ => rest,
            };
            // Walking away shows the steps, even if the spell goes on alone.
            let is_left = is_walking && (def.is_instant() || since > STRIKE_FRAME * 2.0);
            if since < hold && !is_left {
                let kind = Gesture::of(spell);
                let act = if hold > FULL_HOLD {
                    Act::Held { kind, since }
                } else {
                    Act::Released { kind, since }
                };
                return (strike(body, spell).released(since), act);
            }
            self.strike = None;
        }
        if is_walking {
            let frame = clips.walk.start + (self.walked * clips.walk.len() as f32) as usize;
            (frame, Act::Run(self.walked))
        } else if let Some(work) = work.filter(|_| body == Body::OnFoot) {
            work
        } else if self.hurt > 0.0 && !clips.hurt.is_empty() {
            let part = 1.0 - self.hurt / HURT;
            let index = (part * clips.hurt.len() as f32) as usize;
            let frame = clips.hurt.start + index.min(clips.hurt.len() - 1);
            (frame, Act::Hurt(part))
        } else {
            let frame = clips.idle.start + (self.clock / IDLE_FRAME) as usize % clips.idle.len();
            // A crowd that breathes together would look like a machine.
            let own = self.last.x * 1.7 + self.last.y * 2.3;
            (frame, Act::Idle(self.clock + own))
        }
    }
}

/// The heading and the view after turning towards a direction for a while.
pub fn turn_towards(
    heading: f32,
    view: usize,
    facing: Vec2,
    rate: f32,
    seconds: f32,
) -> (f32, usize) {
    let away = turn_between(heading, facing.to_angle());
    let heading = heading + away.clamp(-rate * seconds, rate * seconds);
    (heading, shown_sector(heading, view))
}

/// Near the border between two views the character keeps the current one.
fn shown_sector(heading: f32, view: usize) -> usize {
    let middle = view as f32 * FRAC_PI_4;
    if turn_between(middle, heading).abs() > FRAC_PI_4 * 0.62 {
        sector(heading)
    } else {
        view
    }
}

/// Shortest turn from an angle to another.
pub(super) fn turn_between(from: f32, to: f32) -> f32 {
    (to - from + PI).rem_euclid(TAU) - PI
}
