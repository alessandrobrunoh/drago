//! The own character answers at once. Online the server says where it is and
//! what it does, but its answer comes a round trip late: until then the drawing
//! does what the server is about to do, with the same rules, and then agrees
//! with it. Only the drawing: the [`Position`] of the rules stays the server's.

use std::collections::VecDeque;

use bevy::prelude::*;
use bevy_replicon::prelude::ClientStats;

use super::{DrawSet, Drawn, Glide, TELEPORT, follow_updates};
use crate::{
    actors::{
        ActorKind, Facing, Mover, Position,
        movement::walking_speed,
        player::{COMMITTED, HERE, Order, PlayerCommand},
    },
    battle::Team,
    combat::{
        cast::{
            self, Aim, Casting, Channeling, CombatEvent, Cooldowns, Standing, is_walled, lock_aim,
        },
        control::Freedom,
        damage::{Dead, Shielded},
        definition::{Motion, SpellDef, Targeting, Walk},
        knocked_out::KnockedOut,
        mana::Mana,
        shove::Shove,
        spells::SpellId,
        stats::Sheet,
        status::Statuses,
    },
    config::{MAP_SIZE, STEPS_PER_UPDATE, TICKS_PER_SECOND},
    dungeons::Arriving,
    items::inventory::Inventory,
    mounts::{Calling, Riding},
    net::Online,
    online::LocalPlayer,
    state::AppState,
    world::grid::Map,
};

/// Seconds between two updates of the server.
const UPDATE: f32 = STEPS_PER_UPDATE as f32 / TICKS_PER_SECOND as f32;
/// Longest silence that still means that the next update is on its way. Also the
/// longest wait, beyond the ping, for the server to confirm a cast.
const QUIET: f32 = 3.0 * UPDATE;
/// How much earlier or later than the ping the server may be.
const SLACK: f32 = UPDATE + 0.01;
/// How fast a small difference from the server is absorbed: higher is stiffer.
const PULL: f32 = 10.0;
/// Tiles of difference beyond which the two are not walking the same walk.
const FAR: f32 = 1.5;
/// Tiles under which a walk that ended is where the server says.
const THERE: f32 = 0.02;

/// The walk of the own character, ahead of the server.
struct Ahead {
    at: Vec2,
    mover: Mover,
    /// Where it was drawn and when: the server is compared with where the
    /// prediction was a ping ago, not with where it is now.
    trail: VecDeque<(f64, Vec2)>,
    /// Last position of the server, and when it came.
    report: (Vec2, f64),
    /// Last time it walked or was told to.
    active: f64,
    /// Since when it walks without stopping.
    walking: Option<f64>,
}

impl Ahead {
    fn new(at: Vec2, server: Vec2, now: f64) -> Self {
        Self {
            at,
            mover: Mover::default(),
            trail: VecDeque::from([(now, at)]),
            report: (server, now),
            active: now,
            walking: None,
        }
    }

    fn head_to(&mut self, map: &Map, target: Vec2, now: f64) {
        self.mover.head_to(map, self.at, target);
        self.active = now;
    }

    fn stop(&mut self, now: f64) {
        self.mover.stop();
        self.walking = None;
        self.active = now;
    }

    /// Moves by one frame. `speed` is `None` when it may not walk now. Returns
    /// where it looked while walking.
    fn walk(&mut self, speed: Option<f32>, now: f64, seconds: f32) -> Option<Vec2> {
        let looks = match speed.filter(|_| self.mover.is_moving()) {
            // The walls of the spells are known only to the server.
            Some(speed) => {
                self.active = now;
                self.walking.get_or_insert(now);
                self.mover
                    .advance(&mut self.at, speed, seconds, |_, _| false)
            }
            None => {
                self.mover.halt();
                self.walking = None;
                None
            }
        };
        self.trail.push_back((now, self.at));
        looks
    }

    /// Takes a part of the difference from the server. `false` when the server
    /// is not doing the same walk, and is the one to trust.
    fn agree(&mut self, server: Vec2, lag: f32, now: f64, seconds: f32) -> bool {
        if server != self.report.0 {
            self.report = (server, now);
        }
        let silence = (now - self.report.1) as f32;
        // It stands still for all the time in which we were walking.
        let is_stuck = self.walking.is_some_and(|since| {
            let both = since.max(self.report.1);
            (now - both) as f32 > lag + QUIET
        });
        if is_stuck {
            return false;
        }
        // The moment of our walk that this position of the server tells.
        let told = now - f64::from(silence.min(QUIET) + lag);
        let error = server - self.nearest(server, told);
        if error.length() > FAR {
            return false;
        }
        let step = error * (1.0 - (-PULL * seconds).exp());
        self.at += step;
        // The past moves too, or the same difference would be taken again.
        for (_, at) in &mut self.trail {
            *at += step;
        }
        let oldest = now - f64::from(lag + QUIET + SLACK + UPDATE);
        while self.trail.len() > 2 && self.trail[1].0 < oldest {
            self.trail.pop_front();
        }
        true
    }

    /// Point of the trail around a moment that is nearest to a position.
    fn nearest(&self, to: Vec2, moment: f64) -> Vec2 {
        let slack = f64::from(SLACK);
        let around = self
            .trail
            .iter()
            .zip(self.trail.iter().skip(1))
            .filter(|((from, _), (until, _))| *until >= moment - slack && *from <= moment + slack)
            .map(|(&(_, a), &(_, b))| {
                let way = b - a;
                let part = (to - a).dot(way) / way.length_squared().max(f32::EPSILON);
                a + way * part.clamp(0.0, 1.0)
            })
            .min_by(|a, b| a.distance_squared(to).total_cmp(&b.distance_squared(to)));
        around.unwrap_or_else(|| {
            let closest_time = self
                .trail
                .iter()
                .min_by(|a, b| (a.0 - moment).abs().total_cmp(&(b.0 - moment).abs()));
            closest_time.map_or(self.at, |&(_, at)| at)
        })
    }

    /// Whether the walk is over on both sides.
    fn is_done(&self, server: Vec2, lag: f32, now: f64) -> bool {
        !self.mover.is_moving()
            && (now - self.active) as f32 > lag + QUIET
            && self.at.distance(server) <= THERE
    }
}

/// A cast of the own character, from the key press.
struct OwnCast {
    casting: Casting,
    since: f64,
    /// The server has said something about it.
    confirmed: bool,
    /// The spell has left: the server drives its picture from now on.
    released: bool,
}

impl OwnCast {
    fn def(&self) -> &'static SpellDef {
        self.casting.spell.runic_def(self.casting.rune)
    }

    fn elapsed(&self, now: f64) -> f32 {
        (now - self.since) as f32
    }

    /// Seconds after which it holds the character no more.
    fn end(&self) -> f32 {
        let def = self.def();
        def.cast_time + def.channel.max(def.stand)
    }

    /// How fast the character walks because of it, as [`cast::pace`].
    fn pace(&self, now: f64) -> f32 {
        let def = self.def();
        let elapsed = self.elapsed(now);
        let after = elapsed - def.cast_time;
        if elapsed >= self.end() {
            return 1.0;
        }
        if after >= 0.0 && after < def.stand {
            return 0.0;
        }
        match def.walk() {
            Walk::Still => 0.0,
            Walk::Slowed(share) => 1.0 - share,
            Walk::Free => 1.0,
        }
    }
}

/// What the drawing knows ahead of the server about the own character.
#[derive(Resource)]
pub struct Prediction {
    /// Off draws it from the server alone, to compare.
    pub is_on: bool,
    own: Option<Entity>,
    ahead: Option<Ahead>,
    cast: Option<OwnCast>,
    /// A spell that was given up: what the server still says of it is old.
    cancelled: Option<(SpellId, f64)>,
    /// Where it looks, and until when the server is not heard about it.
    facing: Option<(Vec2, f64)>,
    /// Since when the server alone decides where to walk next.
    yielded: Option<f64>,
    riding: bool,
    /// The cast to show before the server answers.
    pose: Option<Casting>,
}

impl Default for Prediction {
    fn default() -> Self {
        Self {
            is_on: true,
            own: None,
            ahead: None,
            cast: None,
            cancelled: None,
            facing: None,
            yielded: None,
            riding: false,
            pose: None,
        }
    }
}

impl Prediction {
    /// Where the own character looks, when the server has not said it yet.
    pub fn facing(&self) -> Option<Vec2> {
        self.facing.map(|(way, _)| way)
    }

    /// The cast that the own character is shown doing.
    pub fn casting<'a>(&'a self, server: Option<&'a Casting>) -> Option<&'a Casting> {
        self.pose
            .as_ref()
            .or_else(|| server.filter(|casting| !self.is_old(casting.spell)))
    }

    /// The channel that the own character is shown doing.
    pub fn channeling<'a>(&self, server: Option<&'a Channeling>) -> Option<&'a Channeling> {
        server.filter(|channel| self.cancelled.is_none_or(|(it, _)| it != channel.spell))
    }

    /// Whether what the server says of this spell is already known.
    fn is_old(&self, spell: SpellId) -> bool {
        self.cast
            .as_ref()
            .is_some_and(|cast| cast.casting.spell == spell)
            || self.cancelled.is_some_and(|(it, _)| it == spell)
    }

    fn cancel_cast(&mut self, until: f64) {
        if let Some(cast) = self.cast.take() {
            self.cancelled = Some((cast.casting.spell, until));
        }
    }

    /// The server walks on its own from here, as to reach an enemy. It is
    /// followed as soon as it has heard the order.
    fn yield_walk(&mut self, now: f64) {
        if let Some(ahead) = &mut self.ahead {
            ahead.stop(now);
            self.yielded = Some(now);
        }
        self.facing = None;
    }
}

/// The own character, as the server last told it.
#[derive(Clone, Copy)]
struct Told<'a> {
    at: Vec2,
    facing: Vec2,
    statuses: &'a Statuses,
    shove: Option<&'a Shove>,
    sheet: &'a Sheet,
    cooldowns: &'a Cooldowns,
    mana: Option<&'a Mana>,
    inventory: Option<&'a Inventory>,
    riding: Option<&'a Riding>,
    casting: Option<&'a Casting>,
    channeling: Option<&'a Channeling>,
    standing: Option<&'a Standing>,
    order: Option<&'a Order>,
    is_in_arena: bool,
    is_shielded: bool,
    is_calling: bool,
}

/// What changes while the orders of one frame are read.
struct Moment<'a> {
    now: f64,
    lag: f32,
    drawn: Vec2,
    map: &'a Map,
}

impl Prediction {
    /// Until when what the server says is older than what was just done here.
    fn stale(moment: &Moment) -> f64 {
        moment.now + f64::from(moment.lag + QUIET)
    }

    /// The predicted walk, started from where the character is drawn.
    fn ahead(&mut self, told: &Told, moment: &Moment) -> &mut Ahead {
        self.yielded = None;
        self.ahead.get_or_insert_with(|| {
            let is_far = moment.drawn.distance(told.at) > FAR;
            let at = if is_far { told.at } else { moment.drawn };
            Ahead::new(at, told.at, moment.now)
        })
    }

    fn place(&self, moment: &Moment) -> Vec2 {
        self.ahead.as_ref().map_or(moment.drawn, |ahead| ahead.at)
    }

    /// The cast or channel that holds the character: its spell, whether it has to
    /// stand, and the seconds left before it leaves.
    fn held(&self, told: &Told, now: f64) -> Option<(SpellId, bool, Option<f32>)> {
        if let Some(cast) = &self.cast {
            let def = cast.def();
            let elapsed = cast.elapsed(now);
            if elapsed < def.cast_time + def.channel {
                let left = (elapsed < def.cast_time).then_some(def.cast_time - elapsed);
                return Some((cast.casting.spell, def.walk() == Walk::Still, left));
            }
        }
        if let Some(casting) = told.casting.filter(|it| !self.is_old(it.spell)) {
            let is_still = casting.spell.runic_def(casting.rune).walk() == Walk::Still;
            return Some((casting.spell, is_still, Some(casting.remaining())));
        }
        let channel = told.channeling.filter(|it| !self.is_old(it.spell))?;
        let is_still = channel.spell.runic_def(channel.rune).walk() == Walk::Still;
        Some((channel.spell, is_still, None))
    }

    /// `MoveTo` when it is a click, `KeepMoving` when the button is held.
    fn walk_to(&mut self, told: &Told, moment: &Moment, target: Vec2, is_click: bool) {
        let freedom = Freedom::of(told.statuses, told.shove);
        if !freedom.walk || !target.is_finite() {
            return;
        }
        let target = target.clamp(Vec2::ZERO, Vec2::splat(MAP_SIZE as f32));
        let held = self.held(told, moment.now);
        let is_still = held.is_some_and(|(_, is_still, _)| is_still);
        if is_click {
            // As the server: a click gives up what has to be done standing,
            // unless it is about to leave.
            if let Some((spell, true, left)) = held
                && left.is_none_or(|left| left > COMMITTED)
            {
                // Also a cast that only the server has told about.
                self.cast = None;
                self.cancelled = Some((spell, Self::stale(moment)));
            }
        } else if told.is_calling
            || !is_still
                && (matches!(told.order, Some(Order::Cast { .. }))
                    || self.place(moment).distance(target) <= HERE)
        {
            return;
        }
        let ahead = self.ahead(told, moment);
        ahead.head_to(moment.map, target, moment.now);
        // Who is casting keeps looking where it casts.
        let next = ahead.mover.next_point().map(|next| next - ahead.at);
        if self.held(told, moment.now).is_none()
            && let Some(way) = next.and_then(Vec2::try_normalize)
        {
            self.facing = Some((way, Self::stale(moment)));
        }
    }

    /// Shows at once a cast that the server is going to accept. Nothing that
    /// costs or hurts happens here.
    fn begin_cast(
        &mut self,
        told: &Told,
        moment: &Moment,
        spell: SpellId,
        mut aim: Aim,
        units: &Query<(&Position, &ActorKind)>,
    ) {
        let is_riding = told.riding.is_some();
        let Some(inventory) = told.inventory else {
            return;
        };
        let rune = if spell.is_runic() {
            inventory.weapon_rune(is_riding)
        } else {
            None
        };
        let def = spell.runic_def(rune);
        let is_refused = !inventory.knows(spell, is_riding)
            || told.cooldowns.is_on(spell)
            || def.toggle.is_some()
            || told.is_shielded && told.is_in_arena
            || cast::check(
                spell,
                rune,
                told.cooldowns,
                told.mana,
                told.statuses,
                told.shove,
            )
            .is_err();
        // Asked during another cast, it waits on the server as before.
        let is_busy = self
            .cast
            .as_ref()
            .is_some_and(|cast| cast.elapsed(moment.now) < cast.end())
            || told.casting.is_some_and(|it| !self.is_old(it.spell))
            || told.channeling.is_some_and(|it| !self.is_old(it.spell));
        if is_refused || is_busy && !def.is_effortless() || !aim.point.is_finite() {
            return;
        }
        let from = self.place(moment);
        if let Targeting::Unit(_) = def.targeting {
            let Some((target, kind)) = aim.unit.and_then(|unit| units.get(unit).ok()) else {
                return;
            };
            let is_out_of_reach = from.distance(target.0) > def.range + kind.def().radius
                || is_walled(moment.map, def, from, target.0);
            if is_out_of_reach {
                self.yield_walk(moment.now);
                return;
            }
            aim.point = target.0;
            if let Some(ahead) = &mut self.ahead {
                ahead.stop(moment.now);
            }
        }
        if def.is_effortless() {
            return;
        }
        let facing = self.facing().unwrap_or(told.facing);
        let locked = lock_aim(def, from, facing, aim);
        if def.targeting != Targeting::Caster && !matches!(def.motion, Some(Motion::Dodge { .. })) {
            let until = Self::stale(moment) + f64::from(def.cast_time);
            self.facing = Some((locked.direction, until));
        }
        if def.walk() == Walk::Still
            && let Some(ahead) = &mut self.ahead
        {
            ahead.stop(moment.now);
        }
        if def.cast_time <= 0.0 {
            if def.motion.is_some() {
                self.yield_walk(moment.now);
                return;
            }
            if def.channel <= 0.0 && def.stand <= 0.0 {
                return;
            }
        }
        self.cancelled = None;
        self.cast = Some(OwnCast {
            casting: Casting {
                spell,
                rune,
                recast: 0,
                aim: locked,
                elapsed: 0.0,
            },
            since: moment.now,
            confirmed: false,
            released: false,
        });
    }

    fn hear(
        &mut self,
        told: &Told,
        moment: &Moment,
        command: PlayerCommand,
        units: &Query<(&Position, &ActorKind)>,
    ) {
        match command {
            PlayerCommand::MoveTo(target) => self.walk_to(told, moment, target, true),
            PlayerCommand::KeepMoving(target) => self.walk_to(told, moment, target, false),
            PlayerCommand::Cast { spell, aim } => self.begin_cast(told, moment, spell, aim, units),
            PlayerCommand::Stop => {
                if let Some(ahead) = &mut self.ahead {
                    ahead.stop(moment.now);
                }
                self.cancel_cast(Self::stale(moment));
            }
            PlayerCommand::ReleaseSpell { spell } => {
                let is_held = self
                    .cast
                    .as_ref()
                    .is_some_and(|cast| cast.casting.spell == spell && cast.def().held);
                if is_held {
                    self.cancel_cast(Self::stale(moment));
                }
            }
            // The server walks there, or stops, on its own.
            PlayerCommand::Attack(_)
            | PlayerCommand::Finish(_)
            | PlayerCommand::OpenChest
            | PlayerCommand::OpenVault
            | PlayerCommand::Use(_)
            | PlayerCommand::OpenSack(_)
            | PlayerCommand::Talk(_)
            | PlayerCommand::Gather(_)
            | PlayerCommand::Strike(_)
            | PlayerCommand::PassGate(_)
            | PlayerCommand::Claim
            | PlayerCommand::Mount => self.yield_walk(moment.now),
            _ => {}
        }
    }
}

type Own<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        (&'static Position, &'static Facing),
        (&'static mut Drawn, &'static mut Glide),
        (&'static Statuses, Option<&'static Shove>, &'static Sheet),
        (&'static Cooldowns, Option<&'static Mana>),
        (
            Option<&'static Inventory>,
            Option<&'static Riding>,
            Has<Team>,
        ),
        (
            Option<&'static Casting>,
            Option<&'static Channeling>,
            Option<&'static Standing>,
        ),
        (Option<&'static Order>, Has<Shielded>, Has<Calling>),
        (Has<Dead>, Has<KnockedOut>, Option<&'static Arriving>),
    ),
    With<LocalPlayer>,
>;

/// Draws the own character ahead of the server. Runs after [`follow_updates`],
/// which keeps drawing it whenever there is nothing to predict.
pub(super) fn predict(
    time: Res<Time>,
    map: Res<Map>,
    stats: Option<Res<ClientStats>>,
    mut prediction: ResMut<Prediction>,
    mut orders: MessageReader<PlayerCommand>,
    mut events: MessageReader<CombatEvent>,
    mut own: Own,
    units: Query<(&Position, &ActorKind)>,
) {
    let player = own.single_mut().ok().filter(|_| prediction.is_on);
    let Some((
        entity,
        (position, facing),
        (mut drawn, mut glide),
        (statuses, shove, sheet),
        (cooldowns, mana),
        (inventory, riding, is_in_arena),
        (casting, channeling, standing),
        (order, is_shielded, is_calling),
        (is_dead, is_down, arriving),
    )) = player
    else {
        orders.clear();
        events.clear();
        *prediction = Prediction {
            is_on: prediction.is_on,
            ..default()
        };
        return;
    };
    if prediction.own != Some(entity) {
        *prediction = Prediction {
            own: Some(entity),
            riding: riding.is_some(),
            ..default()
        };
    }
    let told = Told {
        at: position.0,
        facing: facing.0,
        statuses,
        shove,
        sheet,
        cooldowns,
        mana,
        inventory,
        riding,
        casting,
        channeling,
        standing,
        order,
        is_in_arena,
        is_shielded,
        is_calling,
    };
    let now = time.elapsed_secs_f64();
    let seconds = time.delta_secs();
    // The command waits for the next step of the server too.
    let lag = stats.map_or(0.0, |stats| stats.rtt as f32) + 1.0 / TICKS_PER_SECOND as f32;
    // Where the prediction leaves the character, if it ends in this frame.
    let before = prediction.ahead.as_ref().map(|ahead| ahead.at);

    // Whatever moves or stops the character without asking is for the server.
    let is_teleported = prediction
        .ahead
        .as_ref()
        .is_some_and(|ahead| ahead.report.0.distance(position.0) > TELEPORT);
    let is_elsewhere = is_teleported || prediction.riding != riding.is_some();
    prediction.riding = riding.is_some();
    let is_out = is_dead
        || is_down
        || arriving.is_some_and(Arriving::is_loading)
        || statuses.is_stunned()
        || statuses.is_untouchable();
    let freedom = Freedom::of(statuses, shove);
    if is_out || is_elsewhere {
        prediction.cast = None;
        prediction.facing = None;
    }
    if is_out || is_elsewhere || !freedom.walk {
        prediction.ahead = None;
        prediction.yielded = None;
    }

    for event in events.read() {
        match *event {
            CombatEvent::Released { caster, spell, .. } if caster == entity => {
                let released = prediction
                    .cast
                    .as_mut()
                    .filter(|cast| cast.casting.spell == spell && !cast.released);
                if let Some(cast) = released {
                    cast.released = true;
                    cast.confirmed = true;
                    if cast.def().motion.is_some() {
                        prediction.yield_walk(now);
                    }
                }
            }
            CombatEvent::Interrupted { caster, .. } if caster == entity => {
                prediction.cancel_cast(now + f64::from(lag + QUIET));
            }
            _ => {}
        }
    }

    let moment = Moment {
        now,
        lag,
        drawn: drawn.0,
        map: &map,
    };
    for &command in orders.read() {
        if !is_out {
            prediction.hear(&told, &moment, command, &units);
        }
    }

    if prediction.cancelled.is_some_and(|(_, until)| until < now) {
        prediction.cancelled = None;
    }
    if let Some(cast) = &mut prediction.cast {
        let spell = cast.casting.spell;
        cast.confirmed |= casting.is_some_and(|it| it.spell == spell)
            || channeling.is_some_and(|it| it.spell == spell);
        let elapsed = cast.elapsed(now);
        if !cast.confirmed && elapsed > lag + QUIET {
            // The server did not take it: back to what it says.
            prediction.cast = None;
            prediction.facing = None;
            prediction.ahead = None;
        } else if elapsed > cast.end() + lag + SLACK {
            prediction.cast = None;
        }
    }

    // The casts of the server count, unless already predicted here.
    let server_pace = cast::pace(
        casting.filter(|it| !prediction.is_old(it.spell)),
        channeling.filter(|it| !prediction.is_old(it.spell)),
        standing
            .filter(|it| it.0 > 0.0 && prediction.cast.is_none() && prediction.cancelled.is_none()),
    );
    let pace = prediction
        .cast
        .as_ref()
        .map_or(1.0, |cast| cast.pace(now))
        .min(server_pace);
    let is_held = prediction.held(&told, now).is_some();

    let yielded = prediction.yielded;
    let mut is_over = false;
    let mut looks = None;
    if let Some(ahead) = &mut prediction.ahead {
        let speed = (freedom.walk && pace > 0.0)
            .then(|| walking_speed(sheet, statuses, inventory, riding, is_in_arena) * pace);
        looks = ahead.walk(speed, now, seconds);
        match yielded {
            // Until then the server still does what was predicted.
            Some(since) => is_over = (now - since) as f32 >= lag,
            None => {
                is_over = !ahead.agree(position.0, lag, now, seconds)
                    || ahead.is_done(position.0, lag, now);
            }
        }
    }
    if is_over {
        prediction.ahead = None;
        prediction.yielded = None;
    }
    if let Some(way) = looks.filter(|_| !is_held) {
        prediction.facing = Some((way, now + f64::from(lag + QUIET)));
    }
    if prediction.facing.is_some_and(|(_, until)| until < now) {
        prediction.facing = None;
    }

    // The wind-up holds its last frame until the server says that it left.
    let is_walking = looks.is_some();
    prediction.pose = prediction.cast.as_ref().and_then(|cast| {
        let cast_time = cast.def().cast_time;
        let elapsed = cast.elapsed(now);
        let is_shown = !cast.released
            && elapsed < cast_time + lag + SLACK
            && !(elapsed >= cast_time && is_walking);
        (is_shown && cast_time > 0.0).then(|| Casting {
            elapsed: elapsed.min(cast_time - 0.001),
            ..cast.casting
        })
    });
    // A dash or a blink that the server is about to do.
    let is_leaping = prediction.cast.as_ref().is_some_and(|cast| {
        cast.def().motion.is_some() && cast.elapsed(now) >= cast.def().cast_time
    });
    if is_leaping && prediction.yielded.is_none() && prediction.ahead.is_some() {
        prediction.yield_walk(now);
    }

    match (&prediction.ahead, before) {
        (Some(ahead), _) => drawn.0 = ahead.at,
        // Back to the server, which glides there as for everybody else.
        (None, Some(at)) => {
            let is_near = at.distance(position.0) <= TELEPORT && !is_elsewhere;
            *glide = if is_near && at.distance(position.0) > THERE {
                Glide {
                    from: at,
                    to: position.0,
                    age: 0.0,
                }
            } else {
                Glide::still(position.0)
            };
            drawn.0 = glide.from;
        }
        (None, None) => {}
    }
}

fn forget(mut prediction: ResMut<Prediction>) {
    *prediction = Prediction {
        is_on: prediction.is_on,
        ..default()
    };
}

/// The systems that move what is drawn online. Apart from the rest of the
/// drawing, so that the tests can run them without a window.
pub fn add_prediction(app: &mut App) {
    app.init_resource::<Prediction>()
        .add_systems(
            Update,
            (follow_updates, predict)
                .chain()
                .in_set(DrawSet::Place)
                .run_if(resource_exists::<Online>),
        )
        .add_systems(OnExit(AppState::Playing), forget);
}

#[cfg(test)]
mod tests;
