//! What each look does when it hits, bursts or goes up. A spell chooses the
//! places and the rhythm, and the look the matter: earth breaks and falls, fire
//! is fast and pointed, light rises and floats, the arcane turns and glitters.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use super::{
    brush::{Blade, CHEST, around, chance, level, scattered, shine_of, swell},
    stage::Stage,
    swarm::{Chunk, Mote, Way},
};
use crate::{
    combat::definition::Look,
    items::catalog::Rune,
    render::scene::effects::{Dab, forms::Form, strokes::Stroke},
};

/// Pieces thrown at once, at most: however strong a blow is, they never hide it.
const FEW: usize = 7;

impl Stage<'_, '_> {
    /// A random direction in the air, more or less high.
    fn anywhere(&mut self, low: f32, high: f32) -> Vec3 {
        let way = self.direction();
        let up = self.between(low, high);
        (level(way) * (1.0 - up * up).max(0.0).sqrt() + Vec3::Y * up).normalize_or(Vec3::Y)
    }

    /// One piece of the matter of a look, thrown from a point.
    pub(super) fn throw(&mut self, look: Look, at: Vec3, velocity: Vec3, size: f32) {
        let kind = self.between(0.0, 1.0);
        self.toss(look, at, velocity, size, kind);
    }

    /// The same, with the kind of piece chosen from 0 to 1.
    fn toss(&mut self, look: Look, at: Vec3, velocity: Vec3, size: f32, kind: f32) {
        let turn = self.between(0.0, TAU);
        let spin = self.between(-5.0, 5.0);
        let life = self.between(0.75, 1.25);
        let mote = |stroke: Stroke, seconds: f32, half: [f32; 2]| Mote {
            velocity,
            turn,
            spin,
            size: half.map(|half| half * size),
            dab: Dab::new(stroke, look).seed(kind * 7.3 + turn),
            ..Mote::new(stroke, look, at, seconds * life)
        };
        // What flies fast and leaves a line.
        let needle = |seconds: f32, long: f32| Mote {
            way: Way::Along,
            slim: 0.24,
            drag: 2.5,
            ..mote(Stroke::Needle, seconds, [long, long * 0.4])
        };
        // Small and short: it must not hide who fights.
        let smoke = |alpha: f32, half: [f32; 2]| {
            let mut puff = mote(Stroke::Smoke, 0.36, half);
            puff.dab = puff.dab.alpha(alpha);
            puff.drag = 4.0;
            puff.pull = 0.5;
            puff.spin *= 0.2;
            puff
        };
        let mut chunk = |form: Form, pull: f32, seconds: f32, half: f32| {
            let axis = self.anywhere(-1.0, 1.0);
            self.add_chunk(Chunk {
                form,
                look,
                at,
                velocity,
                pull,
                age: 0.0,
                life: seconds * life,
                size: half * size,
                shine: shine_of(look),
                turn: Quat::from_axis_angle(axis, turn),
                spin: axis * spin * 0.5,
            });
        };
        match look {
            Look::Stone if kind < 0.6 => chunk(Form::Rock, -15.0, 0.85, 0.13 + 0.2 * kind),
            Look::Stone => self.add_mote(smoke(0.95, [0.1, 0.17])),
            Look::Fire if kind < 0.35 => {
                let mut flame = mote(Stroke::Flame, 0.45, [0.2, 0.3]);
                (flame.turn, flame.spin) = (0.0, 0.0);
                flame.drag = 3.5;
                flame.pull = 3.0;
                self.add_mote(flame);
            }
            Look::Fire => self.add_mote(Mote {
                pull: -4.0,
                ..needle(0.5, 0.17)
            }),
            Look::Light if kind < 0.55 => self.add_mote(Mote {
                drag: 2.2,
                pull: 0.7,
                ..mote(Stroke::Star, 0.65, [0.2, 0.05])
            }),
            Look::Light if kind < 0.75 => self.add_mote(Mote {
                drag: 3.0,
                pull: 1.0,
                turn: 0.0,
                spin: 0.0,
                ..mote(Stroke::Plus, 0.7, [0.11, 0.09])
            }),
            Look::Light => {
                let mut feather = mote(Stroke::Feather, 1.1, [0.2, 0.2]);
                feather.drag = 3.0;
                feather.pull = -1.3;
                feather.spin *= 0.4;
                self.add_mote(feather);
            }
            Look::Arcane if kind < 0.42 => chunk(Form::Crystal, -4.0, 0.6, 0.2 + 0.3 * kind),
            Look::Arcane if kind < 0.68 => self.add_mote(Mote {
                drag: 3.0,
                turn: 0.0,
                spin: 0.0,
                ..mote(Stroke::Glyph, 0.75, [0.15, 0.13])
            }),
            Look::Arcane => self.add_mote(needle(0.4, 0.2)),
            Look::Frost if kind < 0.45 => chunk(Form::Crystal, -11.0, 0.65, 0.16 + 0.25 * kind),
            Look::Frost if kind < 0.7 => self.add_mote(smoke(0.8, [0.1, 0.17])),
            Look::Frost => self.add_mote(Mote {
                drag: 2.0,
                ..mote(Stroke::Star, 0.5, [0.15, 0.04])
            }),
            Look::Dark if kind < 0.5 => self.add_mote(smoke(0.9, [0.1, 0.17])),
            Look::Dark | Look::Rage => self.add_mote(needle(0.42, 0.2)),
            Look::Leaf if kind < 0.75 => self.add_mote(Mote {
                drag: 2.6,
                pull: -1.4,
                ..mote(Stroke::Leaf, 0.95, [0.16, 0.13])
            }),
            Look::Leaf => self.add_mote(mote(Stroke::Star, 0.5, [0.14, 0.04])),
            Look::Arrow if kind < 0.3 => self.add_mote(smoke(0.8, [0.08, 0.15])),
            Look::Arrow | Look::Slash => self.add_mote(needle(0.28, 0.2)),
        }
    }

    /// Matter thrown out of a point, at up to `force` metres in a second.
    pub(super) fn spray(&mut self, look: Look, at: Vec3, count: usize, force: f32) {
        for _ in 0..self.room(count.min(FEW)) {
            let way = self.anywhere(0.05, 0.85);
            let speed = self.between(0.6, 1.0) * force;
            // One or two large ones, and the small ones around.
            let size = 0.8 + 1.1 * self.between(0.0, 1.0).powi(2);
            self.throw(look, at, way * speed, size);
        }
    }

    /// What a blade that burns loses along its way.
    pub(super) fn shed(&mut self, look: Look, at: Vec2, blade: Blade) {
        if shine_of(look) < 0.4 {
            return;
        }
        // Sparks, and stars for the light.
        let kind = if look == Look::Light { 0.3 } else { 0.9 };
        for index in 0..self.room(5) {
            let part = (index as f32 + self.between(0.4, 1.0)) / 5.0;
            let turn = (part - 0.5) * blade.angle * blade.side;
            let way = Vec2::from_angle(turn).rotate(blade.way);
            let far = blade.reach * self.between(0.75, 0.98);
            let from = self.chest(at + way * far);
            // Ahead of the blade, and a little out.
            let ahead = level(way.perp()) * blade.side + level(way) * 0.5;
            let speed = self.between(2.0, 5.0);
            let up = Vec3::Y * self.between(0.2, 1.6);
            let size = self.between(0.6, 1.0);
            self.after(part * 0.06, |stage| {
                stage.toss(look, from, ahead * speed + up, size, kind);
            });
        }
    }

    /// The instant of a blow: a white star and a thin ring. `size` is about its
    /// reach, in metres.
    pub(super) fn flash(&mut self, look: Look, at: Vec3, size: f32) {
        let turn = self.between(0.0, TAU);
        // Wood does not shine: only the blow does.
        let shown = if look == Look::Arrow {
            Look::Slash
        } else {
            look
        };
        // As large as it gets from the first frame.
        let mut spikes = Mote::new(Stroke::Spikes, shown, at, 0.18);
        spikes.size = [size * 1.25, size * 1.4];
        spikes.turn = turn;
        self.add_mote(spikes);
        let mut ring = Mote::new(Stroke::Ring, shown, at, 0.24);
        ring.dab = ring.dab.measure(size * 1.15);
        ring.size = [size * 1.15, size * 1.15];
        self.add_mote(ring);
    }

    /// A blow on somebody, who has to be seen behind it: small, and no smoke.
    pub(super) fn hit(&mut self, look: Look, at: Vec3) {
        self.flash(look, at, 0.38);
        // The part of the kinds of `toss` that are not smoke.
        let [from, to] = match look {
            Look::Stone => [0.0, 0.6],
            Look::Frost => [0.7, 1.0],
            Look::Dark => [0.5, 1.0],
            Look::Arrow => [0.3, 1.0],
            _ => [0.0, 1.0],
        };
        for _ in 0..self.room(2) {
            let way = self.anywhere(0.05, 0.85);
            let speed = self.between(3.0, 5.0);
            let kind = self.between(from, to);
            self.toss(look, at, way * speed, 1.2, kind);
        }
    }

    /// Goes up around a character.
    pub(super) fn rise(&mut self, look: Look, feet: Vec2, count: usize) {
        for _ in 0..self.room(count.min(FEW)) {
            let place = feet + self.direction() * self.between(0.15, 0.55);
            let at = self.stand(place) + Vec3::Y * self.between(0.1, 1.0);
            let speed = Vec3::Y * self.between(0.7, 1.9);
            let life = self.between(0.5, 0.95);
            let (stroke, half) = match look {
                Look::Light => {
                    if self.between(0.0, 1.0) < 0.5 {
                        (Stroke::Plus, 0.12)
                    } else {
                        (Stroke::Star, 0.17)
                    }
                }
                Look::Fire => (Stroke::Flame, 0.17),
                Look::Frost => (Stroke::Drop, 0.11),
                Look::Leaf => (Stroke::Leaf, 0.14),
                Look::Arcane => (Stroke::Glyph, 0.14),
                Look::Dark | Look::Stone => (Stroke::Smoke, 0.15),
                Look::Slash | Look::Arrow | Look::Rage => (Stroke::Needle, 0.18),
            };
            let is_needle = stroke == Stroke::Needle;
            let mut mote = Mote::new(stroke, look, at, life);
            mote.velocity = speed;
            mote.size = [half * 1.7, half * 1.2];
            mote.dab = mote.dab.seed(life * 9.7);
            if is_needle {
                mote.way = Way::Along;
                mote.slim = 0.3;
            }
            let wait = self.between(0.0, 0.25);
            self.after(wait, |stage| stage.add_mote(mote));
        }
    }

    /// Dust that rolls away on the ground, never higher than the hips. Light and
    /// crystals raise none.
    pub(super) fn dust(&mut self, look: Look, ground: Vec2, radius: f32, count: usize) {
        if matches!(look, Look::Light | Look::Arcane) {
            return;
        }
        let count = self.room(count.min(5));
        for index in 0..count {
            let turn = (index as f32 + self.between(0.0, 0.7)) / count as f32 * TAU;
            let way = Vec2::from_angle(turn);
            let at = self.stand(ground + way * radius * 0.35) + Vec3::Y * 0.12;
            let life = self.between(0.3, 0.45);
            let half = (self.between(0.22, 0.3) * radius.clamp(0.4, 1.8).sqrt()).min(0.35);
            let mut puff = Mote::new(Stroke::Smoke, look, at, life);
            puff.velocity = level(way) * radius * 3.0 + Vec3::Y * 0.15;
            puff.drag = 4.2;
            puff.size = [half * 0.5, half];
            puff.dab = puff.dab.seed(turn);
            puff.spin = self.between(-0.6, 0.6);
            self.add_mote(puff);
        }
    }

    /// A front that opens on the ground up to a radius.
    pub(super) fn wave(&mut self, look: Look, ground: Vec2, radius: f32) {
        self.act(ground, 0.35, move |brush, at, part| {
            let dab = Dab::new(Stroke::Ring, look).measure(radius).age(part);
            brush.lay(dab, at, radius, 0.0);
        });
    }

    /// The ground that opens under a blow, and closes slowly.
    pub(super) fn crack(&mut self, look: Look, ground: Vec2, radius: f32, life: f32) {
        let seed = self.between(0.0, 1.0);
        self.act(ground, life, move |brush, at, part| {
            let dab = Dab::new(Stroke::Crack, look).seed(seed).age(part);
            brush.lay(dab, at, radius, 0.0);
        });
    }

    /// Burnt ground, with the light of the burst that goes out over it.
    pub(super) fn scorch(&mut self, look: Look, ground: Vec2, radius: f32) {
        let seed = self.between(0.0, 1.0);
        self.act(ground, 1.6, move |brush, at, part| {
            let dab = Dab::new(Stroke::Scorch, look).seed(seed).age(part);
            brush.lay(dab, at, radius, 0.0);
        });
    }

    /// Rings of what breaks out of the ground, one after the other from the
    /// middle.
    pub(super) fn erupt(&mut self, look: Look, ground: Vec2, radius: f32, life: f32) {
        let seed = self.between(0.0, 10.0);
        let rings = if radius > 1.6 { 2 } else { 1 };
        // From the middle to the border in the first part of its life.
        let spread = 0.22;
        self.act(ground, life, move |brush, at, part| {
            for ring in 0..rings {
                let far = (ring as f32 + 1.0) / rings as f32;
                let count = (radius * far * 3.4).round().max(4.0) as usize;
                for (index, way) in around(count, seed + ring as f32 * 0.4) {
                    let own = chance(index + ring * 31, seed);
                    let place = at + way * radius * (far * 0.86 - own * 0.12);
                    let part = (part - far * spread) / (1.0 - spread);
                    let size = (0.55 + 0.4 * far) * (0.8 + 0.4 * own) * radius.clamp(0.7, 1.4);
                    brush.eruption(look, place, way * 0.5, size, (own, part));
                }
            }
        });
    }

    /// The burst of a spell on the ground, as large as its area. Each look has
    /// shapes of its own, and leaves the middle free: whoever is there has to be
    /// seen.
    pub(super) fn blast(&mut self, look: Look, ground: Vec2, radius: f32) {
        if !self.sees(ground, radius + 2.0) {
            return;
        }
        let middle = self.stand(ground) + Vec3::Y * 0.4;
        let crowd = (radius * 1.2) as usize + 2;
        self.wave(look, ground, radius);
        match look {
            Look::Stone => {
                self.crack(look, ground, radius * 0.95, 1.5);
                self.erupt(look, ground, radius, 0.8);
                self.dust(look, ground, radius, crowd * 2);
                self.spray(look, middle, crowd, 3.2 * radius.sqrt() + 1.5);
            }
            Look::Fire => {
                self.scorch(look, ground, radius * 0.95);
                self.flash(look, middle + Vec3::Y * 0.4, radius * 0.6);
                self.fireball(ground, radius);
                self.erupt(look, ground, radius, 0.55);
                self.spray(look, middle, crowd, 4.5 * radius.sqrt() + 1.0);
            }
            Look::Light => {
                self.pillar(look, ground, radius * 0.28);
                self.after(0.06, |stage| stage.erupt(look, ground, radius, 0.75));
                self.spray(look, middle, crowd, 3.0 * radius.sqrt() + 0.5);
            }
            Look::Arcane => {
                self.seal(Rune::Arcane, ground, radius * 0.75, 0.7);
                self.erupt(look, ground, radius, 0.7);
                self.spray(look, middle, crowd, 3.6 * radius.sqrt());
            }
            Look::Frost => {
                self.erupt(look, ground, radius, 0.9);
                self.dust(look, ground, radius, crowd);
                self.spray(look, middle, crowd, 3.0 * radius.sqrt());
            }
            Look::Dark => {
                self.dust(look, ground, radius, crowd);
                self.erupt(look, ground, radius, 0.6);
                self.spray(look, middle, crowd, 3.0 * radius.sqrt());
            }
            Look::Rage => {
                self.after(0.09, |stage| stage.wave(look, ground, radius * 0.8));
                self.dust(Look::Stone, ground, radius * 0.8, crowd);
                self.spray(look, middle, crowd, 5.0 * radius.sqrt());
            }
            Look::Leaf => {
                self.erupt(look, ground, radius, 0.7);
                self.spray(look, middle, crowd, 3.0 * radius.sqrt());
            }
            Look::Slash | Look::Arrow => {
                self.dust(Look::Stone, ground, radius * 0.7, crowd);
                self.spray(look, middle, crowd, 5.0 * radius.sqrt());
            }
        }
    }

    /// Fire that rolls away, low on the ground.
    pub(super) fn fireball(&mut self, ground: Vec2, radius: f32) {
        // Never in the middle, where somebody has to be seen.
        for index in 0..self.room((radius as usize + 3).min(6)) {
            let way = Vec2::from_angle(index as f32 * 2.4) * (0.6 + 0.4 * chance(index, 0.7));
            let at = self.stand(ground + way * radius * 0.45) + Vec3::Y * 0.2;
            let half = self.between(0.3, 0.45) * radius.clamp(0.6, 1.6).sqrt();
            let life = self.between(0.35, 0.5);
            let mut flame = Mote::new(Stroke::Smoke, Look::Fire, at, life);
            flame.velocity = level(way) * radius * 2.2 + Vec3::Y * self.between(0.6, 1.4);
            flame.drag = 3.0;
            flame.size = [half * 0.7, half];
            flame.dab = flame.dab.seed(chance(index, 0.3));
            self.add_mote(flame);
        }
    }

    /// One column of light on a point.
    pub(super) fn pillar(&mut self, look: Look, ground: Vec2, half: f32) {
        self.act(ground, 0.45, move |brush, at, part| {
            let foot = brush.stand(at);
            // Wide at first, then only a line.
            let half = half.max(0.3);
            brush.beam(look, foot, half, 4.2, swell(part, 0.12, 0.8));
            let ring = Dab::new(Stroke::Ring, look).measure(half * 2.8).age(part);
            brush.lay(ring, at, half * 2.8, 0.0);
        });
    }

    /// The sign of a rune that lights up on the ground.
    pub(super) fn seal(&mut self, rune: Rune, ground: Vec2, half: f32, life: f32) {
        self.act(ground, life, move |brush, at, part| {
            let left = ((1.0 - part) * 2.5).min(1.0);
            let dab = Dab::new(Stroke::Sigil, Look::Arcane)
                .age(0.35 + part)
                .alpha(left);
            brush.sigil(rune, at, half * (0.9 + 0.15 * part), 0.0, dab);
        });
    }

    /// A skin around somebody, that closes on them and stays for a moment.
    pub(super) fn wrap(&mut self, look: Look, owner: Entity, ground: Vec2) {
        self.act_on(owner, ground, 0.8, move |brush, at, part| {
            let half = 1.05 + 0.7 * (1.0 - (part * 5.0).min(1.0)).powi(2);
            let left = ((1.0 - part) * 2.0).min(1.0);
            let middle = brush.stand(at) + Vec3::Y * CHEST;
            let dab = Dab::new(Stroke::Bubble, look).alpha(left * 0.9);
            brush.face(dab, middle, half, 0.0);
        });
    }

    /// Pieces that go around somebody and then fly into them, for what makes
    /// stronger.
    pub(super) fn gather(&mut self, look: Look, owner: Entity, ground: Vec2) {
        let form = match look {
            Look::Stone => Form::Rock,
            Look::Arcane | Look::Frost => Form::Crystal,
            _ => Form::Orb,
        };
        self.act_on(owner, ground, 0.55, move |brush, at, part| {
            let feet = brush.stand(at);
            let far = 1.15 * (1.0 - part * part * 0.85);
            for (index, way) in around(4, part * TAU * 0.9) {
                let up = CHEST * (0.4 + part * 0.8);
                let place = feet + level(way) * far + Vec3::Y * up;
                let back = Vec2::from_angle(-0.7).rotate(way);
                let from = feet + level(back) * far + Vec3::Y * (up - 0.12);
                brush.tail(look, from, place, 0.13, 0.9);
                let size = if form == Form::Orb { 0.14 } else { 0.3 };
                let place = Transform::from_translation(place)
                    .with_scale(Vec3::splat(size))
                    .with_rotation(Quat::from_rotation_y(part * 9.0 + index as f32));
                brush.solid(form, look, place, 0.0);
            }
        });
    }

    /// Things that fall softly over an area, for as long as `life`.
    pub(super) fn shower(&mut self, look: Look, ground: Vec2, radius: f32, count: usize) {
        for (index, way) in scattered(self.room(count)) {
            let at = self.stand(ground + way * radius) + Vec3::Y * self.between(1.6, 2.6);
            let stroke = match look {
                Look::Light => Stroke::Feather,
                Look::Leaf => Stroke::Leaf,
                Look::Arcane => Stroke::Glyph,
                Look::Frost => Stroke::Star,
                _ => Stroke::Needle,
            };
            let life = self.between(0.9, 1.3);
            let mut mote = Mote::new(stroke, look, at, life);
            mote.velocity = Vec3::new(self.between(-0.5, 0.5), -1.6, self.between(-0.5, 0.5));
            mote.size = [0.27, 0.24];
            mote.turn = self.between(-0.9, 0.9);
            mote.spin = self.between(-1.5, 1.5);
            self.after(chance(index, 0.2) * 0.35, |stage| stage.add_mote(mote));
        }
    }

    /// Sound, seen: arcs that leave a mouth all around, one after the other.
    pub(super) fn shout(&mut self, look: Look, owner: Entity, ground: Vec2, radius: f32) {
        for turn in 0..2 {
            self.after(turn as f32 * 0.12, |stage| {
                stage.act_on(owner, ground, 0.42, move |brush, at, part| {
                    let far = radius * (0.12 + 0.88 * (1.0 - (1.0 - part).powi(2)));
                    let middle = brush.stand(at) + Vec3::Y * CHEST * 0.9;
                    for (_, way) in around(4, PI / 4.0) {
                        let dab = Dab::new(Stroke::Cut, look).age(0.3 + part * 0.7);
                        brush.canvas.sweep(
                            dab,
                            middle,
                            [level(way), level(way.perp())],
                            [-0.5, 0.5],
                            [far * 0.82, far],
                        );
                    }
                });
            });
        }
    }
}
