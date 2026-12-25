//! Air of the four zones: loops of a few seconds.

use std::f32::consts::TAU;

use super::synth::{Clip, Filter, Rng, Wave, glide, swell};

const SECONDS: f32 = 9.0;
/// Part of the end that is mixed into the start.
const SEAM: f32 = 1.0;

/// Wind that grows and drops. `low` and `high` are the frequencies it reaches.
fn wind(seed: u32, low: f32, high: f32, narrow: f32) -> Clip {
    let mut rng = Rng::new(seed);
    let (mut filter, mut soft) = (Filter::default(), Filter::default());
    Clip::new(SECONDS + SEAM, |t| {
        // Gusts whose periods fit in the loop.
        let turn = t / SECONDS * TAU;
        let gust = 0.5 + 0.28 * (turn * 2.0).sin() + 0.2 * (turn * 3.0 + 1.3).sin();
        let air = filter
            .pass(rng.noise(), glide(low, high, gust), narrow)
            .middle;
        soft.pass(air, high * 1.5, 0.1).low * (0.35 + 0.65 * gust)
    })
}

/// A few quick notes of a bird.
fn bird(seed: u32) -> Clip {
    let mut rng = Rng::new(seed);
    let mut clip = Clip::silence(0.1);
    let base = rng.between(2300.0, 3600.0);
    for index in 0..2 + (rng.unit() * 3.0) as usize {
        let (from, to) = (rng.between(0.9, 1.25), rng.between(0.85, 1.3));
        let mut wave = Wave::default();
        let note = Clip::new(0.09, |t| {
            wave.sine(base * glide(from, to, t / 0.09)) * swell(t, 0.09, 0.3)
        });
        clip.add(&note, index as f32 * 0.12, 1.0);
    }
    clip.echo(0.5, 0.5)
}

fn with(mut clip: Clip, extra: &Clip, at: f32, gain: f32) -> Clip {
    clip.add_around(extra, at, gain);
    clip
}

pub fn meadow() -> Clip {
    let clip = wind(401, 260.0, 900.0, 0.15).looped(SEAM);
    let clip = with(clip, &bird(402), 1.1, 0.05);
    let clip = with(clip, &bird(403), 3.9, 0.035);
    with(clip, &bird(404), 6.4, 0.045)
}

pub fn forest() -> Clip {
    // Leaves are higher and never stop.
    let mut rng = Rng::new(411);
    let mut filter = Filter::default();
    let leaves = Clip::new(SECONDS + SEAM, |t| {
        let shake = 0.5 + 0.5 * (t / SECONDS * TAU * 4.0).sin();
        filter.pass(rng.noise(), 3300.0, 0.1).middle * (0.08 + 0.1 * shake)
    });
    let mut clip = wind(412, 190.0, 620.0, 0.2);
    clip.add(&leaves, 0.0, 0.7);
    let clip = clip.looped(SEAM);
    let clip = with(clip, &bird(413), 2.2, 0.03);
    with(clip, &bird(414), 6.9, 0.022)
}

pub fn rocks() -> Clip {
    let mut clip = wind(421, 240.0, 700.0, 0.72);
    clip.add(&wind(422, 120.0, 330.0, 0.3), 0.0, 1.0);
    clip.looped(SEAM)
}

pub fn ash() -> Clip {
    let mut clip = wind(431, 60.0, 190.0, 0.3);
    clip.add(&wind(432, 300.0, 520.0, 0.6), 0.0, 0.3);
    let mut clip = clip.looped(SEAM);
    // Embers.
    let mut rng = Rng::new(433);
    for _ in 0..46 {
        let tone = rng.between(1100.0, 4200.0);
        let mut filter = Filter::default();
        let mut grain = Rng::new((tone * 10.0) as u32);
        let spark = Clip::new(0.03, |t| {
            filter.pass(grain.noise(), tone, 0.5).middle * (-t / 0.005).exp()
        });
        clip.add_around(&spark, rng.unit() * SECONDS, rng.between(0.03, 0.16));
    }
    clip
}
