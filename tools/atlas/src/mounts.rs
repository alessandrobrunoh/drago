//! Project the stride on the ground, then add height in screen pixels.
use crate::{
    Point,
    characters::{link, seated},
    paint::Canvas,
    palette::*,
};

pub const NAMES: &[&str] = &["Horse", "FrostWolf", "VharokCub"];
const CUB: usize = 2;
// The lip stays fixed through the three fire frames, only the throat pulses.
pub const MOUTH: [(i16, i16); 5] = [(0, 8), (31, 15), (40, 25), (31, 36), (0, 49)];

struct Pose {
    kind: usize,
    d: usize,
    f: usize,
    rise: i32,
    reach: i32,
    wave: i32,
}

impl Pose {
    fn coat(&self) -> Ramp {
        [CHESTNUT, ICE_FUR, SCALE][self.kind]
    }
    fn length(&self) -> i32 {
        [11, 14, 12][self.kind]
    }
    fn back(&self) -> i32 {
        [26, 22, 24][self.kind] + self.rise
    }

    fn at(&self, a: i32, s: i32, h: i32) -> Point {
        let (x, y) = [(0, 10), (8, 6), (10, 0), (8, -6), (0, -10)][self.d];
        ((a * x - s * y) / 10, (a * y + s * x) / 20 - h)
    }

    fn running(&self) -> bool {
        (12..20).contains(&self.f)
    }

    fn leg(&self, c: &mut Canvas, end: i32, side: i32) {
        // Forefeet reach while the hind pair pushes off, then fold under
        // the chest as the hind pair overtakes. Offset the far pair a beat.
        let (stride, lift) = if self.running() {
            let i = (self.f - 12 + usize::from(side < 0)) % 8;
            if end > 0 {
                [
                    (4, 0),
                    (-2, 0),
                    (-8, 2),
                    (-10, 6),
                    (-6, 9),
                    (1, 10),
                    (9, 7),
                    (11, 4),
                ][i]
            } else {
                [
                    (-6, 7),
                    (-1, 10),
                    (6, 8),
                    (10, 4),
                    (5, 0),
                    (-1, 0),
                    (-8, 3),
                    (-11, 6),
                ][i]
            }
        } else {
            (side * 2, 0)
        };
        let lift = if self.kind == 1 { lift * 2 / 3 } else { lift };
        let a = end * self.length();
        let hip = self.at(a, side * 5, self.back() - 7);
        let knee = self.at(
            a + stride / 2 + end * (2 + lift / 3),
            side * 5,
            if self.kind == 0 { 10 } else { 8 } + lift / 2 + self.rise,
        );
        let foot = self.at(a + stride, side * 5, lift + 2);
        let [dark, mid, light] = self.coat();
        let tone = if side < 0 { dark } else { mid };
        link(c, hip, knee, 3, dark);
        link(c, hip, (knee.0 - 1, knee.1 - 1), 2, tone);
        link(c, knee, foot, 1, dark);
        c.line((knee.0 - 1, knee.1), (foot.0 - 1, foot.1), tone);
        if side > 0 {
            c.line((hip.0 - 2, hip.1), (knee.0 - 2, knee.1 - 1), light);
        }
        let (x, y) = foot;
        if self.kind == CUB {
            c.oval((x, y - 1), 4, 2, tone);
            for i in [-3, 0, 3] {
                c.rect((x + i, y), 2, 2, BONE[2]);
            }
            return;
        }
        if self.kind == 1 {
            c.oval((x, y), 3, 2, dark);
            c.oval((x, y - 1), 3, 1, if side > 0 { light } else { mid });
            c.rect((x - 2, y), 2, 1, mid);
            return;
        }
        c.rect((x - 1, y - 2), 3, 2, BONE[1]);
        c.rect((x - 2, y), 5, 2, NIGHT[1]);
        c.rect((x - 2, y), 2, 1, NIGHT[2]);
    }

    fn tail(&self, c: &mut Canvas) {
        if self.kind == CUB {
            let mut last = self.at(-12, 0, self.back() - 6);
            for i in 1..=8 {
                let (x, y) = self.at(
                    -12 - 4 * i,
                    i * (self.wave + 5) / 4,
                    14 + (i - 4) * (i - 4) / 2 + if self.d >= 3 { i / 2 } else { 0 },
                );
                let r = 6 - i / 2;
                link(c, last, (x, y), r, SCALE[0]);
                link(c, last, (x, y - 1), r - 1, SCALE[1]);
                c.poly(
                    &[(x - 3, y - r + 2), (x - 4, y - r - 4), (x + 2, y - r + 1)],
                    BELLY[1],
                );
                c.line((x - 2, y - r + 1), (x + 1, y - r + 1), SCALE[2]);
                last = (x, y);
            }
            return;
        }
        if self.kind == 1 {
            let [dark, mid, light] = ICE_FUR;
            let root = self.at(-16, 0, self.back() - 2);
            let bend = self.at(-27, 2, self.back() - 5);
            let tip = if self.d == 4 {
                self.at(-34, self.wave + 10, self.back() + 3)
            } else {
                self.at(-40, self.wave + 4, self.back() + self.wave - 1)
            };
            link(c, root, bend, 5, dark);
            link(c, root, (bend.0, bend.1 - 1), 4, mid);
            let (x, y) = bend;
            c.poly(
                &[(x, y + 5), (x + 3, y - 4), tip, (tip.0 + 1, tip.1 + 6)],
                mid,
            );
            c.poly(
                &[
                    tip,
                    (x, y - 3),
                    (x - 4, y),
                    (x, y + 1),
                    (tip.0 + 3, tip.1 + 5),
                ],
                light,
            );
            c.line((x, y - 3), (root.0, root.1 - 3), light);
            return;
        }
        let root = self.at(-15, 0, 23 + self.rise);
        let bend = self.at(-21, 0, 19 + self.rise);
        let tip = self.at(
            if self.running() { -34 } else { -25 },
            self.wave,
            if self.running() {
                17 + self.wave
            } else {
                8 + self.d as i32
            },
        );
        link(c, root, bend, 3, INK);
        link(c, bend, tip, 3, INK);
        link(c, root, bend, 2, NIGHT[1]);
        link(c, bend, tip, 2, NIGHT[1]);
        c.line((bend.0 - 2, bend.1), (tip.0 - 1, tip.1), NIGHT[2]);
        c.poly(
            &[tip, (tip.0 + 3, tip.1 - 3), (tip.0 + 1, tip.1 + 5)],
            NIGHT[1],
        );
    }

    fn head(&self, c: &mut Canvas) {
        if self.kind == CUB {
            return self.cub(c);
        }
        if self.kind == 1 {
            return self.wolf(c);
        }
        let a = 20 + self.reach;
        let h = 34 + self.rise - if self.running() { 3 } else { 0 };
        let (x, y) = self.at(a, 0, h);
        let base = self.at(11, 0, 21 + self.rise);
        let [dark, mid, light] = CHESTNUT;
        link(c, base, (x, y), 6, dark);
        link(c, (base.0 - 1, base.1 - 1), (x - 1, y), 5, mid);
        link(c, (base.0 - 3, base.1 - 2), (x - 4, y), 2, light);
        for i in 0..4 {
            let (u, v) = self.at(a - 3 - i * 2, 0, h - i * 3);
            let back = if self.d == 0 || self.d == 4 { 2 } else { 4 };
            c.poly(
                &[
                    (u, v - 4),
                    (u + 3, v + 2),
                    (u - back - 2, v + 5),
                    (u - back, v),
                ],
                NIGHT[1],
            );
            c.line((u - 1, v - 3), (u - back, v + 1), NIGHT[2]);
        }
        for s in [-1, 1] {
            let u = x + s * 4;
            c.poly(&[(u - 2, y - 3), (u + s, y - 10), (u + 2, y - 3)], mid);
            c.line((u, y - 5), (u + s, y - 8), dark);
        }
        if self.d == 4 {
            return;
        }
        let (u, v) = self.at(a + 9, 0, h - 6);
        c.oval((x, y), 7, 6, dark);
        c.oval((x - 1, y - 1), 6, 5, mid);
        link(c, (x, y - 1), (u, v), 4, mid);
        link(c, (x - 1, y - 3), (u - 1, v - 2), 1, BONE[2]);
        c.oval((u, v), 4, 3, LEATHER[0]);
        c.oval((u - 1, v - 1), 3, 2, LEATHER[2]);
        for s in [-1, 1] {
            if self.d == 0 || s == 1 {
                c.rect((u + s * 2 - 1, v - 1), 2, 2, INK);
            }
            if s == 1 && self.d != 0 {
                continue;
            }
            let eye = x + if self.d == 0 { s * 4 } else { 1 };
            c.rect((eye - 1, y - 2), 3, 3, INK);
            c.dot((eye - 1, y - 2), BONE[2]);
            c.line((eye - 2, y - 4), (eye + 1, y - 4), light);
            let ring = (u + s * 4, v + 1);
            c.line((eye + s * 3, y - 3), ring, LEATHER[0]);
            c.oval(ring, 1, 1, GOLD[1]);
            c.dot(ring, GOLD[2]);
        }
        c.poly(
            &[
                (x - 5, y - 5),
                (x + 3, y - 7),
                (x - 2, y - 2),
                (x - 6, y - 1),
            ],
            NIGHT[1],
        );
        c.line((x - 4, y - 5), (x, y - 6), NIGHT[2]);
    }

    fn cub(&self, c: &mut Canvas) {
        let open = self.f >= 41;
        let (x, y) = self.at(22 + self.reach, 0, self.back() + 6);
        let base = self.at(13, 0, self.back() - 6);
        link(c, base, (x, y), 9, SCALE[0]);
        link(c, base, (x - 1, y - 1), 8, SCALE[1]);
        let glow = (36..=44).contains(&self.f);
        let throat = if glow { FIRE } else { BELLY };
        for i in 0..4 {
            let u = base.0 + [0, 4, 5, 4, 0][self.d] + i;
            let v = base.1 + 5 - i * 3;
            c.oval((u, v), 6, 3, throat[0]);
            c.oval((u, v - 1), 5, 2, throat[1]);
            if glow {
                c.oval((u, v - 1), 2 + (self.f as i32 % 3), 2, throat[2]);
            }
        }
        for s in [-1, 1] {
            let p = |i, j| (x + s * i, y + j);
            c.poly(
                &[p(4, -5), p(10, -6), p(15, -16), p(9, -12), p(5, -11)],
                BONE[1],
            );
            c.poly(&[p(5, -9), p(15, -16), p(9, -9)], BONE[2]);
            for j in [-3, 2] {
                c.poly(
                    &[p(5, j), p(16, j - 4), p(11, j + 4), p(6, j + 6)],
                    SCALE[0],
                );
                c.poly(&[p(6, j), p(15, j - 3), p(8, j + 3)], SCALE[2]);
            }
        }
        c.oval((x, y), 11, 9, SCALE[0]);
        c.oval((x - 1, y - 1), 10, 8, SCALE[1]);
        c.poly(
            &[(x - 6, y - 5), (x - 3, y - 12), (x + 3, y - 6), (x, y - 2)],
            SCALE[2],
        );
        c.line((x - 6, y - 6), (x - 2, y - 9), BELLY[2]);
        let (u, v) = if open {
            let (a, b) = MOUTH[self.d];
            (a as i32, -(b as i32))
        } else {
            self.at(
                32 + self.reach,
                0,
                self.back() + if self.d == 3 { -1 } else { 1 },
            )
        };
        if open && self.d != 0 {
            link(c, (x + 5, y + 2), (u, v + 3), 4, SCALE[0]);
            link(c, (x + 6, y), (u, v - 4), 3, SCALE[1]);
        }
        if self.d != 4 {
            for s in [-1, 1] {
                if self.d != 0 && s == 1 {
                    continue;
                }
                let i = x + if self.d == 0 { s * 6 } else { 2 };
                c.oval((i, y), 4, 3, INK);
                c.oval((i, y), 3, 2, BELLY[1]);
                c.rect((i - 2, y - 1), 4, 2, BELLY[2]);
                c.rect((i, y - 1), 2, 4, INK);
                c.dot((i, y - 1), BONE[2]);
                c.line((i - s * 3, y - 1), (i + s * 4, y - 4), INK);
                c.line((i - s * 3, y - 3), (i + s * 4, y - 6), SCALE[2]);
            }
        }
        if self.d == 4 && !open {
            return;
        }
        c.oval((u, v + 2), 6, 3, BELLY[1]);
        c.oval((u, v + 1), 6, if open { 5 } else { 1 }, INK);
        if open {
            c.oval((u, v + 1), 5, 3, FIRE[1]);
            c.oval((u, v + 1), 3, 2, FIRE[2]);
        }
        let lip = v - if open { 4 } else { 1 };
        c.oval((u, lip), 6, 3, SCALE[1]);
        c.oval((u - 1, lip - 1), 4, 2, SCALE[2]);
        for s in [-1, 1] {
            c.rect((u + s * 3 - 1, lip - 1), 2, 1, INK);
            c.poly(
                &[
                    (u + s * 5, lip + 1),
                    (u + s * 3, lip + 1),
                    (u + s * 4, lip + 4),
                ],
                BONE[2],
            );
        }
    }

    fn wing(&self, c: &mut Canvas, s: i32) {
        let (span, lift, thrust) = match self.f {
            29..=35 => [
                (18, 13, 0),
                (35, 25, -5),
                (52, 36, -9),
                (42, 5, 26),
                (37, 1, 24),
                (27, 7, 12),
                (19, 12, 3),
            ][self.f - 29],
            _ => (18 + self.wave, 14 + self.wave, 0),
        };
        let root = self.at(-6, s * 5, self.back() - 2);
        let p = |width, height, forward| {
            let (x, y) = self.at(forward, 0, self.back() + height);
            if self.d == 2 && thrust > 10 {
                (x + width * 2 / 3, y + s * 8)
            } else {
                let side = if self.d == 2 { -1 } else { s };
                (x + side * width, y + if self.d == 2 { s * 5 } else { 0 })
            }
        };
        let wrist = p(span / 2, lift, thrust / 2);
        let tip = p(span, lift - 7, thrust);
        let mut last = tip;
        for (w, h) in [(span * 4 / 5, lift / 2 - 7), (span / 2, -5), (8, -7)] {
            let claw = p(w, h, thrust);
            let scallop = (
                (last.0 + claw.0 + wrist.0) / 3,
                (last.1 + claw.1 + wrist.1) / 3,
            );
            c.poly(&[wrist, last, scallop, claw, root], MEMBRANE[1]);
            c.poly(&[wrist, scallop, claw], MEMBRANE[0]);
            c.line(wrist, claw, MEMBRANE[2]);
            last = claw;
        }
        for (a, b) in [(root, wrist), (wrist, tip)] {
            link(c, a, b, 1, SCALE[0]);
            c.line(a, b, SCALE[2]);
        }
        c.oval(wrist, 2, 2, SCALE[1]);
        c.poly(
            &[wrist, (wrist.0 - 2, wrist.1), (wrist.0 + 1, wrist.1 - 5)],
            BONE[2],
        );
    }

    fn swipe(&self, c: &mut Canvas) {
        let (reach, side, h) = [
            (14, 9, 6),
            (10, 13, 14),
            (17, 16, 23),
            (35, 10, 10),
            (32, -4, 7),
            (23, 1, 5),
            (16, 4, 3),
        ][self.f - 22];
        let root = self.at(12, 5, self.back() - 6);
        let paw = self.at(reach, side, h);
        let elbow = self.at((reach + 12) / 2, side + 5, h + 2);
        for (a, b) in [(root, elbow), (elbow, paw)] {
            link(c, a, b, 4, SCALE[0]);
            link(c, a, (b.0 - 1, b.1 - 1), 3, SCALE[1]);
            c.line((a.0 - 1, a.1 - 2), (b.0 - 1, b.1 - 2), SCALE[2]);
        }
        for i in [-4, 0, 4] {
            let spread = if self.d == 2 { i / 2 } else { 0 };
            let knuckle = self.at(reach, side + i, h - spread);
            let tip = self.at(reach + 8, side + i, h - 4 - spread);
            c.oval(knuckle, 3, 3, SCALE[2]);
            link(c, knuckle, tip, 1, BONE[1]);
            c.line(knuckle, tip, BONE[2]);
        }
    }

    fn wolf(&self, c: &mut Canvas) {
        let [dark, mid, light] = ICE_FUR;
        let a = 23 + self.reach;
        let h = self.back() + 3 - if self.running() { 3 } else { 0 };
        let (x, y) = self.at(a, 0, h);
        let base = self.at(14, 0, self.back() - 5);
        link(c, base, (x, y), 8, dark);
        link(c, (base.0 - 1, base.1 - 2), (x, y), 7, mid);
        for s in [-1, 1] {
            let p = |i, j| (x + s * i, y + j);
            c.poly(&[p(2, -5), p(8, -13), p(8, -1)], light);
            c.poly(&[p(4, -5), p(7, -10), p(7, -3)], dark);
            for j in [0, 5] {
                c.poly(
                    &[
                        p(6, j - 5),
                        p(12, j + 2),
                        p(9, j + 1),
                        p(10, j + 5),
                        p(3, j + 3),
                    ],
                    mid,
                );
                c.poly(&[p(6, j - 5), p(11, j + 1), p(5, j - 1)], light);
            }
        }
        c.oval((x, y), 8, 7, mid);
        c.oval((x - 1, y - 2), 7, 5, light);
        if self.d == 4 {
            return;
        }
        let (u, v) = self.at(a + 9, 0, h - 4);
        link(c, (x, y + 3), (u, v), 4, light);
        c.oval((u, v + 2), 3, 1, dark);
        c.oval((u, v - 1), 2, 1, INK);
        c.dot((u - 1, v - 2), NIGHT[2]);
        for s in [-1, 1] {
            if self.d != 0 && s == 1 {
                continue;
            }
            let i = x + if self.d == 0 { s * 4 } else { 4 };
            c.poly(
                &[(i + s * 5, y - 4), (i - s * 2, y), (i + s * 4, y + 3)],
                dark,
            );
            c.rect((i - 2, y - 1), 5, 3, INK);
            c.rect((i - 1, y), 3, 2, FROST[1]);
            c.rect((i, y - 1), 2, 1, FROST[1]);
            c.dot((i - 1, y), FROST[2]);
            c.line((i - s * 2, y - 1), (i + s * 3, y - 3), INK);
        }
    }
}

fn layer(c: &mut Canvas, draw: impl FnOnce(&mut Canvas)) {
    let mut part = Canvas::new((176, 144), c.anchor);
    draw(&mut part);
    part.outline(INK);
    image::imageops::overlay(&mut c.image, &part.image, 0, 0);
}

pub fn frame(c: &mut Canvas, kind: usize, index: usize) {
    let d = index / 45;
    let f = match index % 45 {
        22.. if kind != CUB => 6,
        f => f,
    };
    let (rise, reach, wave) = match f {
        12..=19 => [
            (-1, 1, 0),
            (0, 0, 2),
            (2, 0, 3),
            (1, 1, 2),
            (-1, 2, 0),
            (0, 3, -2),
            (3, 4, -3),
            (2, 3, -2),
        ][f - 12],
        20 => (-3, -4, 4),
        21 => (-1, -2, 2),
        22..=28 => [
            (0, 0, 0),
            (1, -2, 2),
            (2, -3, 4),
            (-2, 4, -4),
            (-2, 3, -3),
            (-1, 2, -2),
            (0, 1, -1),
        ][f - 22],
        29..=35 => [
            (0, 0, 0),
            (1, -1, 2),
            (3, -3, 4),
            (-3, 4, -3),
            (-2, 3, -2),
            (-1, 2, -1),
            (0, 1, 0),
        ][f - 29],
        36..=44 => [
            (0, 0, 0),
            (1, -1, 1),
            (2, -2, 2),
            (3, -3, 3),
            (4, -4, 4),
            (0, 4, 1),
            (0, 4, 0),
            (0, 4, -2),
            (0, 4, -3),
        ][f - 36],
        _ => [
            (0, 0, 0),
            (0, 0, 2),
            (1, 0, 3),
            (1, 1, 1),
            (1, 1, -2),
            (0, 1, -3),
        ][f % 6],
    };
    let p = Pose {
        kind,
        d,
        f,
        rise,
        reach,
        wave,
    };
    if kind == CUB {
        p.wing(c, -1);
        if d != 2 {
            p.wing(c, 1)
        }
    }
    if d < 3 {
        p.tail(c)
    }
    for end in [-1, 1] {
        p.leg(c, end, -1)
    }
    if d >= 3 {
        layer(c, |c| p.head(c))
    }
    if d == 4 && (22..=28).contains(&f) {
        layer(c, |c| p.swipe(c))
    }
    let back = p.back();
    let (x, y) = p.at(0, 0, back);
    let [dark, mid, light] = p.coat();
    let rump = p.at(-p.length() + 1, 0, back - 6);
    let chest = p.at(p.length() - 1, 0, back - 6);
    link(c, rump, chest, 7, dark);
    link(
        c,
        (rump.0 - 1, rump.1 - 1),
        (chest.0 - 1, chest.1 - 1),
        6,
        mid,
    );
    for end in [-1, 1] {
        if end != 1 || !(22..=28).contains(&f) {
            p.leg(c, end, 1);
        }
        let (u, v) = p.at(end * p.length(), 0, back - 6);
        c.oval((u, v), 7, 7, mid);
        c.oval((u - 2, v - 4), 4, 2, light);
        c.line((u - 5, v - 2), (u - 6, v + 1), light);
        c.line((u + 5, v + 2), (u + 3, v + 5), dark);
    }
    if d >= 3 {
        p.tail(c)
    }
    if kind == CUB && d == 2 {
        p.wing(c, 1)
    }
    let width = if kind == 1 { 7 } else { 8 };
    c.oval((x, y + 3), width + 1, width - 1, INK);
    c.oval((x, y + 3), width, width - 2, GOLD[1]);
    c.oval((x, y + 2), width, width - 2, LEATHER[0]);
    c.oval((x - 1, y), 7, 3, LEATHER[1]);
    c.rect((x - 6, y - 2), 8, 1, LEATHER[2]);
    c.rect((x - 1, y + 4), 3, 3, GOLD[1]);
    c.rect((x - 1, y + 4), 2, 1, GOLD[2]);
    c.outline(INK);
    if d == 2 {
        layer(c, |c| p.head(c))
    }
    if f >= 6 {
        let lean = if p.running() {
            3
        } else if matches!(f, 20 | 21 | 23 | 24 | 30 | 31 | 36..=40) {
            -2
        } else if matches!(f, 25 | 32 | 41..=44) {
            3
        } else {
            0
        };
        let motion = if p.running() { f - 6 } else { f % 6 };
        let mut rider = Canvas::new((176, 144), c.anchor);
        seated(&mut rider, d, motion, (x, y), lean);
        image::imageops::overlay(&mut c.image, &rider.image, 0, 0);
    }
    if d < 2 {
        layer(c, |c| p.head(c))
    }
    if (22..=28).contains(&f) && d != 4 {
        layer(c, |c| p.swipe(c))
    }
    if d == 1 || d == 2 {
        let start = p.at(if p.running() { 12 } else { 9 }, 5, back + 5);
        let end = if kind != 0 {
            p.at(19 + reach, 5, back - 3)
        } else {
            p.at(29 + reach, 4, 27 + rise - if p.running() { 3 } else { 0 })
        };
        let sag = ((start.0 + end.0) / 2, end.1 + 3);
        c.line(start, sag, INK);
        c.line(sag, end, INK);
        c.line((start.0, start.1 - 1), (sag.0, sag.1 - 1), LEATHER[2]);
        c.oval(end, 1, 1, GOLD[1]);
    }
}
