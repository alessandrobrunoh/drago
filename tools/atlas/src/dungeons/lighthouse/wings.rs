//! Wings of a moth. Shape and pattern are drawn once, flat, and then turned and
//! squeezed as the wing beats: the marks move together with it.
use super::mixed;
use crate::{Point, paint::Canvas, palette::*};

type Spot = (f32, f32);

/// Where a wing is on the screen. Its own coordinates go from the root to the tip
/// and from the front edge to the back.
pub struct Sail {
    root: Spot,
    along: Spot,
    across: Spot,
}

impl Sail {
    /// `side` is -1 for a wing on the left. The angle, in degrees, is how high the
    /// tip is. `size` is the length of a unit along the wing, and across it.
    pub fn new((x, y): Point, side: f32, angle: f32, (long, wide): Spot) -> Self {
        let (s, k) = angle.to_radians().sin_cos();
        Self {
            root: (x as f32, y as f32),
            along: (side * k * long, -s * long),
            across: (side * s * wide, k * wide),
        }
    }

    fn at(&self, (a, b): Spot) -> Point {
        (
            (self.root.0 + a * self.along.0 + b * self.across.0).round() as i32,
            (self.root.1 + a * self.along.1 + b * self.across.1).round() as i32,
        )
    }

    pub fn fill(&self, c: &mut Canvas, color: Color, points: &[Spot]) {
        let points: Vec<_> = points.iter().map(|&p| self.at(p)).collect();
        c.poly(&points, color);
    }

    pub fn trace(&self, c: &mut Canvas, color: Color, points: &[Spot]) {
        for pair in points.windows(2) {
            c.line(self.at(pair[0]), self.at(pair[1]), color);
        }
    }

    pub fn disc(&self, c: &mut Canvas, color: Color, (a, b): Spot, r: f32) {
        let rim: Vec<_> = (0..14)
            .map(|i| {
                let (s, k) = (i as f32 / 14.0 * std::f32::consts::TAU).sin_cos();
                self.at((a + r * k, b + r * s))
            })
            .collect();
        c.poly(&rim, color);
    }
}

/// Colors of a wing.
#[derive(Clone, Copy)]
pub struct Dyes {
    pub night: Ramp,
    pub dust: Ramp,
    pub ring: Color,
    pub fire: Color,
    pub glint: Color,
}

impl Dyes {
    /// The same wing on the side that the light does not reach.
    pub fn shaded(self) -> Self {
        let dim = |color| mixed(color, NIGHT[1]);
        Self {
            night: [self.night[0], self.night[0], self.night[1]],
            dust: self.dust.map(dim),
            ring: dim(self.ring),
            fire: dim(self.fire),
            glint: dim(self.glint),
        }
    }
}

/// A false eye, which looks at whoever is in front.
fn eye(c: &mut Canvas, sail: &Sail, dyes: &Dyes, (a, b): Spot, r: f32) {
    sail.disc(c, dyes.night[0], (a, b), r);
    sail.disc(c, dyes.ring, (a, b), r * 0.82);
    sail.disc(c, dyes.fire, (a + 0.6, b + 0.6), r * 0.64);
    sail.disc(c, INK, (a, b), r * 0.42);
    let (x, y) = sail.at((a, b));
    c.rect((x - 2, y - 3), 2, 2, dyes.glint);
}

/// The wing in front: a hooked tip, a dark border with a row of embers, a bone
/// line in waves and a great eye.
pub fn fore(c: &mut Canvas, sail: &Sail, dyes: &Dyes) {
    let [dark, night, haze] = dyes.night;
    let [shade, dust, light] = dyes.dust;
    #[rustfmt::skip]
    sail.fill(c, night, &[
        (0.,0.),(14.,-9.),(34.,-16.),(58.,-18.),(80.,-14.),(96.,-5.),(104.,7.),(98.,14.),
        (97.,24.),(91.,29.),(89.,39.),(80.,42.),(74.,50.),(62.,48.),(50.,51.),(34.,44.),
        (18.,30.),(4.,14.),
    ]);
    #[rustfmt::skip]
    sail.fill(c, dust, &[
        (3.,0.),(16.,-5.),(36.,-11.),(58.,-13.),(76.,-9.),(85.,1.),(82.,9.),(83.,17.),
        (76.,24.),(74.,33.),(64.,35.),(58.,41.),(48.,40.),(34.,35.),(20.,24.),(6.,11.),
    ]);
    #[rustfmt::skip]
    sail.fill(c, shade, &[
        (5.,9.),(20.,12.),(38.,22.),(54.,30.),(64.,35.),(58.,41.),(48.,40.),(34.,35.),(20.,24.),
    ]);
    #[rustfmt::skip]
    sail.fill(c, light, &[
        (8.,-2.),(18.,-5.),(36.,-11.),(58.,-13.),(74.,-9.),(66.,-5.),(48.,-4.),(30.,0.),(16.,3.),
    ]);
    // Veins.
    for end in [(83., 4.), (78., 21.), (66., 34.), (48., 39.), (30., 32.)] {
        sail.trace(c, shade, &[(8., 3.), end]);
    }
    // Two lines in waves, one light and one dark, inside the border.
    #[rustfmt::skip]
    let waves = [
        (77.,-11.),(87.,1.),(84.,9.),(85.,18.),(78.,25.),(76.,35.),(65.,37.),(59.,43.),(48.,42.),
        (34.,37.),
    ];
    sail.trace(c, light, &waves);
    let inner = waves.map(|(a, b)| (a - 1.4, b - 1.4));
    sail.trace(c, light, &inner);
    sail.trace(c, dark, &waves.map(|(a, b)| (a - 5.5, b - 4.0)));
    // The tip is paler, and embers follow the edge.
    sail.trace(
        c,
        haze,
        &[
            (20., -11.),
            (40., -16.),
            (60., -17.),
            (80., -13.),
            (95., -4.),
        ],
    );
    for spot in [(94., 4.), (92., 18.), (86., 31.), (74., 42.)] {
        sail.disc(c, dyes.ring, spot, 2.6);
    }
    eye(c, sail, dyes, (57., 10.), 14.5);
    // Crescents towards the body.
    sail.fill(c, dark, &[(28., -7.), (32., 0.), (29., 8.), (26., 0.)]);
    sail.trace(c, light, &[(33., -6.), (36., 1.), (33., 9.)]);
}

/// The wing behind, with a tail.
pub fn hind(c: &mut Canvas, sail: &Sail, dyes: &Dyes) {
    let [dark, night, haze] = dyes.night;
    let [shade, dust, light] = dyes.dust;
    #[rustfmt::skip]
    sail.fill(c, night, &[
        (0.,-4.),(20.,-9.),(42.,-7.),(58.,1.),(67.,13.),(64.,21.),(67.,30.),(60.,37.),(58.,50.),
        (63.,66.),(68.,80.),(63.,92.),(54.,88.),(50.,70.),(44.,55.),(34.,52.),(28.,45.),
        (18.,42.),(12.,32.),(2.,14.),
    ]);
    #[rustfmt::skip]
    sail.fill(c, shade, &[
        (3.,-1.),(20.,-5.),(40.,-3.),(54.,5.),(58.,14.),(55.,21.),(56.,28.),(49.,34.),(46.,42.),
        (36.,42.),(28.,36.),(18.,33.),(12.,24.),(4.,10.),
    ]);
    #[rustfmt::skip]
    sail.fill(c, dust, &[
        (8.,-1.),(24.,-4.),(40.,-3.),(52.,5.),(54.,16.),(42.,30.),(28.,26.),(14.,12.),
    ]);
    for end in [(54., 20.), (44., 38.), (26., 34.)] {
        sail.trace(c, night, &[(8., 4.), end]);
    }
    #[rustfmt::skip]
    sail.trace(c, light, &[
        (55.,4.),(60.,14.),(57.,21.),(58.,29.),(51.,35.),(48.,44.),(37.,45.),(28.,39.),(18.,36.),
    ]);
    // The tail, with its own light line and a drop at the end.
    sail.trace(c, haze, &[(52., 48.), (56., 66.), (60., 80.)]);
    sail.disc(c, light, (60., 83.), 4.0);
    sail.disc(c, dark, (60., 83.), 1.6);
    eye(c, sail, dyes, (38., 14.), 11.);
}
