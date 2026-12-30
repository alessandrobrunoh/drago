//! Sounds of spells, steps, deaths and interface.

use super::synth::{Clip, Filter, Rng, Wave, glide, hz, pluck, swell};

/// Air moved by something fast. The frequency goes up to the middle and back.
fn whoosh(seed: u32, seconds: f32, low: f32, high: f32, narrow: f32) -> Clip {
    let mut rng = Rng::new(seed);
    let mut filter = Filter::default();
    Clip::new(seconds, |t| {
        let force = swell(t, seconds, 0.4);
        let air = filter.pass(rng.noise(), glide(low, high, force), narrow);
        air.middle * force
    })
}

/// A heavy body hitting something: a low note that falls quickly.
fn thud(high: f32, low: f32, decay: f32) -> Clip {
    let mut wave = Wave::default();
    Clip::new(decay * 6.0, |t| {
        let note = low + (high - low) * (-t / (decay * 0.35)).exp();
        wave.sine(note) * pluck(t, 0.002, decay)
    })
}

/// Short burst of filtered noise.
fn crack(seed: u32, frequency: f32, narrow: f32, decay: f32) -> Clip {
    let mut rng = Rng::new(seed);
    let mut filter = Filter::default();
    Clip::new(decay * 6.0, |t| {
        filter.pass(rng.noise(), frequency, narrow).middle * pluck(t, 0.001, decay)
    })
}

/// Metal or glass: notes that do not agree, each with its own length.
fn ring(partials: &[(f32, f32)], decay: f32) -> Clip {
    let mut waves: Vec<Wave> = partials.iter().map(|_| Wave::default()).collect();
    Clip::new(decay * 6.0, |t| {
        partials
            .iter()
            .zip(&mut waves)
            .enumerate()
            .map(|(index, (&(frequency, gain), wave))| {
                let decay = decay / (1.0 + index as f32 * 0.5);
                wave.sine(frequency) * gain * pluck(t, 0.002, decay)
            })
            .sum()
    })
}

/// Soft bell, the voice of magic.
fn bell(note: f32, decay: f32) -> Clip {
    let base = hz(note);
    ring(
        &[(base, 1.0), (base * 2.0, 0.35), (base * 3.01, 0.18)],
        decay,
    )
}

/// Voice of a beast: a rough low note through a mouth that opens and closes.
fn growl(seed: u32, seconds: f32, from: f32, to: f32, mouth: f32) -> Clip {
    let mut rng = Rng::new(seed);
    let (mut a, mut b) = (Wave::default(), Wave::default());
    let (mut throat, mut nose) = (Filter::default(), Filter::default());
    let mut shiver = 0.0;
    Clip::new(seconds, |t| {
        let part = t / seconds;
        shiver += (rng.noise() - shiver) * 0.02;
        let note = glide(from, to, part) * (1.0 + shiver * 0.9);
        let voice = a.saw(note) + b.saw(note * 0.503) * 0.8 + rng.noise() * 0.35;
        let open = swell(t, seconds, 0.35);
        let low = throat.pass(voice, mouth * (0.5 + open), 0.62).middle;
        let high = nose.pass(voice, mouth * 2.6 * (0.6 + open), 0.5).middle;
        let tremble = 0.75 + 0.25 * (t * 170.0).sin();
        (low + high * 0.5) * open.sqrt() * tremble
    })
}

pub fn swing() -> Clip {
    whoosh(11, 0.2, 500.0, 2600.0, 0.55).faded()
}

pub fn claw() -> Clip {
    let mut clip = whoosh(21, 0.15, 900.0, 4200.0, 0.6);
    clip.add(&whoosh(22, 0.15, 800.0, 3600.0, 0.6), 0.04, 0.9);
    clip.add(&whoosh(23, 0.17, 700.0, 3000.0, 0.6), 0.08, 0.8);
    clip.add(&growl(24, 0.24, 120.0, 80.0, 420.0), 0.0, 0.5);
    clip.faded()
}

pub fn whirl() -> Clip {
    let mut clip = whoosh(31, 0.24, 380.0, 1900.0, 0.6);
    clip.add(&whoosh(32, 0.26, 420.0, 2300.0, 0.6), 0.14, 0.9);
    clip.faded()
}

pub fn hit() -> Clip {
    let mut clip = thud(210.0, 70.0, 0.05);
    clip.add(&crack(41, 1500.0, 0.2, 0.018), 0.0, 1.1);
    clip.add(&crack(42, 480.0, 0.4, 0.04), 0.004, 0.7);
    clip.drive(1.6).faded()
}

pub fn heavy_hit() -> Clip {
    let mut clip = thud(170.0, 42.0, 0.12);
    clip.add(&crack(51, 1100.0, 0.2, 0.05), 0.0, 1.2);
    let metal = ring(
        &[(523.0, 0.3), (1187.0, 0.22), (1731.0, 0.16), (2790.0, 0.1)],
        0.16,
    );
    clip.add(&metal, 0.003, 0.8);
    clip.drive(1.8).echo(0.35, 0.3).faded()
}

pub fn hurt() -> Clip {
    let mut clip = growl(61, 0.2, 260.0, 150.0, 800.0);
    clip.add(&thud(160.0, 70.0, 0.04), 0.0, 0.5);
    clip.faded()
}

pub fn shot() -> Clip {
    // The string first, then the arrow that leaves.
    let mut wave = Wave::default();
    let mut clip = Clip::new(0.22, |t| {
        let note = glide(230.0, 150.0, t / 0.05);
        wave.triangle(note) * pluck(t, 0.001, 0.035)
    });
    clip.add(&crack(71, 2400.0, 0.3, 0.008), 0.0, 0.9);
    clip.add(&whoosh(72, 0.18, 1400.0, 5200.0, 0.5), 0.015, 0.8);
    clip.faded()
}

pub fn arrow_hit() -> Clip {
    let mut clip = thud(420.0, 150.0, 0.025);
    clip.add(&crack(81, 2600.0, 0.35, 0.01), 0.0, 1.0);
    clip.add(&crack(82, 750.0, 0.5, 0.025), 0.002, 0.7);
    clip.faded()
}

pub fn light_cast() -> Clip {
    let mut clip = whoosh(91, 0.22, 1200.0, 4200.0, 0.5);
    for (index, note) in [81.0, 88.0, 93.0].into_iter().enumerate() {
        clip.add(&bell(note, 0.07), 0.02 + index as f32 * 0.03, 0.5);
    }
    clip.echo(0.4, 0.4).faded()
}

pub fn light_hit() -> Clip {
    let mut clip = bell(86.0, 0.09);
    clip.add(&bell(93.0, 0.07), 0.015, 0.7);
    clip.add(&crack(101, 3400.0, 0.3, 0.03), 0.0, 0.7);
    clip.add(&thud(300.0, 110.0, 0.04), 0.0, 0.6);
    clip.echo(0.35, 0.35).faded()
}

pub fn heal() -> Clip {
    let mut clip = Clip::silence(0.1);
    for (index, note) in [72.0, 76.0, 79.0, 84.0, 88.0].into_iter().enumerate() {
        clip.add(&bell(note, 0.18), index as f32 * 0.065, 0.6);
    }
    clip.add(&whoosh(111, 0.6, 1500.0, 5200.0, 0.4), 0.0, 0.25);
    clip.echo(0.8, 0.6).faded()
}

/// Many voices singing a chord.
fn choir(seconds: f32, notes: &[f32]) -> Clip {
    let mut clip = Clip::silence(seconds);
    for (index, &note) in notes.iter().enumerate() {
        for shift in [-0.09, 0.07] {
            let mut wave = Wave::default();
            let mut filter = Filter::default();
            let voice = Clip::new(seconds, |t| {
                let quiver = (t * 33.0 + index as f32).sin() * 0.12;
                let tone = wave.saw(hz(note + shift + quiver));
                let sung = filter.pass(tone, 950.0, 0.55);
                (sung.middle + sung.low * 0.4) * swell(t, seconds, 0.25)
            });
            clip.add(&voice, 0.0, 0.3);
        }
    }
    clip
}

pub fn holy() -> Clip {
    let mut clip = choir(0.9, &[60.0, 67.0, 72.0, 76.0]);
    clip.add(&bell(84.0, 0.25), 0.02, 0.5);
    clip.echo(0.9, 0.6).faded()
}

pub fn purify() -> Clip {
    let mut wave = Wave::default();
    let mut clip = Clip::new(0.45, |t| {
        wave.sine(glide(700.0, 2100.0, t / 0.4)) * swell(t, 0.45, 0.5) * 0.4
    });
    clip.add(&whoosh(121, 0.5, 2000.0, 6500.0, 0.4), 0.0, 0.8);
    clip.add(&bell(91.0, 0.2), 0.3, 0.6);
    clip.add(&bell(96.0, 0.2), 0.36, 0.5);
    clip.echo(0.7, 0.5).faded()
}

pub fn dark_cast() -> Clip {
    let (mut a, mut b) = (Wave::default(), Wave::default());
    let mut filter = Filter::default();
    let clip = Clip::new(0.5, |t| {
        let note = glide(190.0, 72.0, t / 0.5);
        let tone = a.saw(note) + b.saw(note * 1.06);
        let shake = 0.6 + 0.4 * (t * 95.0).sin();
        filter.pass(tone, glide(1500.0, 300.0, t / 0.5), 0.6).low * swell(t, 0.5, 0.15) * shake
    });
    clip.echo(0.5, 0.5).faded()
}

pub fn dark_hit() -> Clip {
    let mut clip = thud(150.0, 48.0, 0.09);
    clip.add(
        &ring(&[(311.0, 0.4), (330.0, 0.4), (467.0, 0.2)], 0.12),
        0.0,
        0.8,
    );
    clip.add(&crack(131, 600.0, 0.4, 0.06), 0.0, 0.8);
    clip.echo(0.45, 0.4).faded()
}

/// A violet note that turns, with a second one a step behind: lighter than the
/// dark one, colder than the light one.
pub fn arcane_cast() -> Clip {
    let mut wave = Wave::default();
    let mut clip = Clip::new(0.3, |t| {
        wave.triangle(glide(660.0, 990.0, t / 0.3)) * swell(t, 0.3, 0.3) * 0.35
    });
    for (index, note) in [79.0, 86.0, 91.0].into_iter().enumerate() {
        clip.add(&bell(note, 0.08), 0.02 + index as f32 * 0.04, 0.45);
    }
    clip.add(&whoosh(151, 0.25, 900.0, 3600.0, 0.5), 0.0, 0.5);
    clip.echo(0.5, 0.4).faded()
}

pub fn arcane_hit() -> Clip {
    let mut clip = bell(80.0, 0.1);
    clip.add(
        &ring(&[(1244.0, 0.3), (1318.0, 0.3)], 0.1),
        0.0,
        0.6,
    );
    clip.add(&crack(161, 2400.0, 0.4, 0.04), 0.0, 0.6);
    clip.add(&thud(260.0, 90.0, 0.05), 0.0, 0.6);
    clip.echo(0.4, 0.35).faded()
}

pub fn frost() -> Clip {
    let mut rng = Rng::new(141);
    let mut clip = whoosh(142, 0.55, 2200.0, 6000.0, 0.35);
    // Splinters of ice, thinner and thinner.
    for index in 0..26 {
        let at = rng.unit().powi(2) * 0.6;
        let pitch = rng.between(1900.0, 6200.0);
        let gain = 0.45 * (1.0 - index as f32 / 32.0);
        let shard = ring(&[(pitch, 1.0), (pitch * 1.51, 0.5)], 0.03);
        clip.add(&shard, at, gain);
    }
    clip.add(&thud(130.0, 60.0, 0.08), 0.0, 0.6);
    clip.echo(0.5, 0.4).faded()
}

/// Pebbles and blocks falling at random.
fn rubble(seed: u32, seconds: f32, pieces: usize) -> Clip {
    let mut rng = Rng::new(seed);
    let mut clip = Clip::silence(seconds);
    for index in 0..pieces {
        let at = rng.unit().powf(1.6) * seconds * 0.8;
        let tone = rng.between(180.0, 1100.0);
        let piece = crack(seed + index as u32, tone, 0.6, rng.between(0.008, 0.03));
        clip.add(&piece, at, rng.between(0.3, 1.0));
    }
    clip
}

pub fn stone() -> Clip {
    let mut clip = rubble(151, 0.45, 22);
    clip.add(&thud(120.0, 55.0, 0.08), 0.0, 0.9);
    clip.add(&thud(140.0, 60.0, 0.06), 0.13, 0.7);
    clip.drive(1.4).echo(0.3, 0.25).faded()
}

pub fn rage() -> Clip {
    // A war horn and the shout that follows it.
    let (mut a, mut b) = (Wave::default(), Wave::default());
    let mut filter = Filter::default();
    let mut clip = Clip::new(0.65, |t| {
        let note = glide(98.0, 147.0, t / 0.09);
        let tone = a.saw(note) + b.saw(note * 1.007);
        let open = swell(t, 0.65, 0.25);
        filter.pass(tone, 300.0 + 1500.0 * open, 0.4).low * open
    });
    clip.add(&growl(161, 0.5, 190.0, 140.0, 620.0), 0.05, 0.7);
    clip.drive(1.8).echo(0.6, 0.35).faded()
}

pub fn dash() -> Clip {
    let mut clip = whoosh(171, 0.34, 450.0, 3600.0, 0.55);
    clip.add(&whoosh(172, 0.22, 900.0, 5200.0, 0.4), 0.05, 0.6);
    clip.add(&thud(140.0, 70.0, 0.03), 0.0, 0.5);
    clip.faded()
}

pub fn fire() -> Clip {
    let mut rng = Rng::new(181);
    let (mut body, mut air) = (Filter::default(), Filter::default());
    let seconds = 0.62;
    let mut clip = Clip::new(seconds, |t| {
        let force = swell(t, seconds, 0.3);
        let noise = rng.noise();
        let shake = 0.8 + 0.2 * (t * 60.0).sin();
        let low = body.pass(noise, 320.0 + 500.0 * force, 0.35).low;
        let high = air.pass(noise, 1900.0, 0.3).middle;
        (low * 1.6 + high * 0.45) * force * shake
    });
    for index in 0..14 {
        let spark = crack(190 + index, rng.between(1500.0, 4200.0), 0.6, 0.006);
        clip.add(&spark, rng.unit() * 0.5, rng.between(0.2, 0.7));
    }
    clip.drive(1.7).faded()
}

/// A short hiss between ticks, with embers popping through it.
pub fn burn() -> Clip {
    let mut clip = whoosh(501, 0.26, 650.0, 2100.0, 0.4);
    for (seed, at) in [(502, 0.02), (503, 0.065), (504, 0.17)] {
        clip.add(&crack(seed, 3300.0, 0.55, 0.009), at, 0.7);
    }
    clip.drive(1.3).faded()
}

pub fn shield() -> Clip {
    let mut clip = thud(220.0, 105.0, 0.055);
    clip.add(&bell(74.0, 0.14), 0.01, 0.65);
    clip.add(&bell(81.0, 0.18), 0.07, 0.45);
    clip.echo(0.35, 0.28).faded()
}

pub fn chain() -> Clip {
    let mut clip = whoosh(511, 0.32, 500.0, 1800.0, 0.5);
    for (at, pitch) in [(0.0, 960.0), (0.07, 1120.0), (0.13, 1350.0), (0.18, 1550.0)] {
        let link = ring(&[(pitch, 0.7), (pitch * 2.43, 0.45)], 0.027);
        clip.add(&link, at, 0.65);
    }
    clip.add(&crack(512, 2400.0, 0.65, 0.035), 0.22, 0.9);
    clip.add(&thud(185.0, 72.0, 0.06), 0.22, 0.85);
    clip.faded()
}

pub fn quake() -> Clip {
    let mut clip = rubble(521, 1.05, 38);
    for (at, gain) in [(0.0, 1.0), (0.19, 0.85), (0.47, 0.65)] {
        clip.add(&thud(115.0, 39.0, 0.16), at, gain);
    }
    clip.add(&blast(561, 1.1, 960.0, 90.0), 0.03, 0.85);
    clip.drive(1.8).echo(0.5, 0.3).faded()
}

/// Close the sound quickly; no echo after the cut.
pub fn silence() -> Clip {
    let mut wave = Wave::default();
    let mut clip = Clip::new(0.34, |t| {
        wave.sine(glide(830.0, 105.0, t / 0.34)) * swell(t, 0.34, 0.82)
    });
    clip.add(&whoosh(571, 0.32, 850.0, 3500.0, 0.5), 0.0, 0.6);
    clip.faded()
}

/// Noise that closes, from a bright flash to a far rumble.
fn blast(seed: u32, seconds: f32, high: f32, low: f32) -> Clip {
    let mut rng = Rng::new(seed);
    let mut filter = Filter::default();
    Clip::new(seconds, |t| {
        let tone = glide(high, low, (t / seconds).sqrt());
        filter.pass(rng.noise(), tone, 0.25).low * pluck(t, 0.003, seconds * 0.24)
    })
}

pub fn explosion() -> Clip {
    let mut clip = blast(201, 1.0, 5200.0, 130.0);
    clip.add(&thud(120.0, 32.0, 0.2), 0.0, 1.3);
    clip.add(&rubble(202, 0.7, 16), 0.12, 0.35);
    clip.drive(2.2).echo(0.7, 0.35).faded()
}

pub fn slam() -> Clip {
    let mut clip = thud(105.0, 34.0, 0.17);
    clip.add(&blast(211, 0.6, 2200.0, 110.0), 0.0, 0.9);
    clip.add(&rubble(212, 0.6, 20), 0.05, 0.5);
    clip.drive(2.0).echo(0.5, 0.3).faded()
}

pub fn roar() -> Clip {
    let mut clip = growl(221, 1.5, 92.0, 58.0, 520.0);
    clip.add(&growl(222, 1.4, 141.0, 80.0, 760.0), 0.04, 0.8);
    clip.add(&blast(223, 1.2, 900.0, 160.0), 0.05, 0.4);
    clip.drive(2.6).echo(1.1, 0.45).faded()
}

pub fn charge() -> Clip {
    // Air and power sucked in, louder and louder until the spell starts.
    let mut rng = Rng::new(231);
    let mut filter = Filter::default();
    let mut wave = Wave::default();
    let seconds = 0.95;
    Clip::new(seconds, |t| {
        let part = t / seconds;
        let force = part.powi(2) * swell(t, seconds, 0.93).sqrt();
        let air = filter
            .pass(rng.noise(), glide(280.0, 2100.0, part), 0.65)
            .middle;
        (air + wave.sine(glide(70.0, 190.0, part)) * 0.35) * force
    })
    .faded()
}

pub fn step_grass() -> Clip {
    let mut clip = crack(241, 1700.0, 0.1, 0.016);
    clip.add(&crack(242, 2600.0, 0.1, 0.012), 0.028, 0.7);
    clip.add(&thud(110.0, 70.0, 0.015), 0.0, 0.5);
    clip.faded()
}

pub fn step_stone() -> Clip {
    let mut clip = crack(251, 950.0, 0.55, 0.01);
    clip.add(&crack(252, 2300.0, 0.4, 0.006), 0.012, 0.6);
    clip.add(&thud(190.0, 95.0, 0.014), 0.0, 0.7);
    clip.faded()
}

pub fn dragon_step() -> Clip {
    let mut clip = thud(88.0, 36.0, 0.09);
    clip.add(&crack(261, 380.0, 0.3, 0.05), 0.0, 0.7);
    clip.add(&rubble(262, 0.25, 7), 0.03, 0.3);
    clip.drive(1.6).faded()
}

/// Two feet of a running animal, one right after the other.
pub fn hoof() -> Clip {
    let mut clip = thud(165.0, 62.0, 0.026);
    clip.add(&crack(265, 720.0, 0.5, 0.012), 0.0, 0.8);
    clip.add(&thud(140.0, 56.0, 0.03), 0.075, 0.85);
    clip.add(&crack(266, 560.0, 0.5, 0.014), 0.075, 0.7);
    clip.faded()
}

/// A whistle, and an animal that comes to a halt.
pub fn mount_call() -> Clip {
    const WHISTLE: f32 = 0.34;
    let mut wave = Wave::default();
    let mut rng = Rng::new(267);
    let mut breath = Filter::default();
    let mut clip = Clip::new(WHISTLE, |t| {
        let part = t / WHISTLE;
        // Down for an instant, then up to the call.
        let note = if part < 0.35 {
            glide(1500.0, 1150.0, part / 0.35)
        } else {
            glide(1150.0, 2100.0, (part - 0.35) / 0.65)
        };
        let air = breath.pass(rng.noise(), note, 0.8).middle;
        (wave.sine(note) * 0.5 + air * 0.25) * swell(t, WHISTLE, 0.6)
    });
    for (at, gain) in [(0.2, 0.5), (0.36, 0.8), (0.55, 1.0)] {
        clip.add(&hoof(), at, gain);
    }
    clip.add(&crack(268, 1500.0, 0.1, 0.05), 0.62, 0.35);
    clip.faded()
}

pub fn enemy_death() -> Clip {
    let mut clip = growl(271, 0.36, 300.0, 90.0, 700.0);
    clip.add(&blast(272, 0.4, 2600.0, 300.0), 0.12, 0.6);
    clip.add(&thud(150.0, 60.0, 0.05), 0.22, 0.8);
    clip.faded()
}

pub fn dragon_death() -> Clip {
    let mut clip = growl(281, 2.0, 128.0, 38.0, 600.0);
    clip.add(&growl(282, 1.8, 190.0, 52.0, 880.0), 0.05, 0.7);
    clip.add(&thud(90.0, 30.0, 0.25), 1.25, 1.6);
    clip.add(&rubble(283, 0.9, 26), 1.25, 0.7);
    clip.drive(2.4).echo(1.2, 0.45).faded()
}

pub fn player_death() -> Clip {
    let mut clip = hurt();
    for (index, note) in [69.0, 65.0, 62.0, 57.0].into_iter().enumerate() {
        clip.add(&bell(note, 0.3), 0.12 + index as f32 * 0.19, 0.7);
    }
    clip.add(&thud(95.0, 40.0, 0.18), 0.12, 0.9);
    clip.echo(1.0, 0.5).faded()
}

pub fn chest_open() -> Clip {
    // The hinges, then the reward.
    let mut wave = Wave::default();
    let mut filter = Filter::default();
    let mut clip = Clip::new(0.4, |t| {
        let note = 95.0 + 45.0 * (t * 9.0).sin();
        filter.pass(wave.saw(note), 1300.0, 0.75).middle * swell(t, 0.4, 0.5) * 0.35
    });
    clip.add(&thud(170.0, 80.0, 0.05), 0.0, 0.7);
    let tune = [
        (67.0, 0.32),
        (72.0, 0.42),
        (76.0, 0.52),
        (79.0, 0.62),
        (84.0, 0.76),
    ];
    for (note, at) in tune {
        clip.add(&bell(note, 0.24), at, 0.6);
        clip.add(&bell(note - 12.0, 0.2), at, 0.3);
    }
    clip.echo(0.9, 0.5).faded()
}

/// Cloth that opens, and something moves inside.
pub fn sack() -> Clip {
    let mut clip = whoosh(295, 0.2, 700.0, 1900.0, 0.4);
    clip.add(&crack(296, 620.0, 0.6, 0.03), 0.06, 0.6);
    clip.add(&thud(180.0, 95.0, 0.03), 0.12, 0.5);
    clip.faded()
}

/// A few coins that fall on each other.
pub fn coins() -> Clip {
    let mut clip = Clip::silence(0.1);
    for (at, pitch, gain) in [
        (0.0, 1.0, 0.8),
        (0.07, 1.19, 1.0),
        (0.13, 0.94, 0.7),
        (0.21, 1.33, 0.6),
    ] {
        let coin = ring(
            &[
                (2640.0 * pitch, 0.5),
                (4110.0 * pitch, 0.35),
                (5870.0 * pitch, 0.2),
            ],
            0.05,
        );
        clip.add(&coin, at, gain);
        clip.add(&crack(297, 3200.0, 0.3, 0.004), at, 0.4 * gain);
    }
    clip.faded()
}

pub fn equip() -> Clip {
    let mut clip = crack(291, 900.0, 0.3, 0.02);
    let metal = ring(&[(1870.0, 0.5), (2710.0, 0.35), (4130.0, 0.2)], 0.05);
    clip.add(&metal, 0.03, 0.7);
    clip.add(&thud(200.0, 110.0, 0.02), 0.0, 0.7);
    clip.faded()
}

/// An axe that bites into a trunk: dull wood, then a splinter.
pub fn chop() -> Clip {
    let mut clip = thud(330.0, 125.0, 0.032);
    clip.add(&crack(601, 1300.0, 0.35, 0.012), 0.0, 1.1);
    clip.add(&crack(602, 520.0, 0.65, 0.028), 0.003, 0.9);
    clip.add(&crack(603, 2100.0, 0.5, 0.006), 0.055, 0.35);
    clip.drive(1.3).faded()
}

/// Metal against rock, and the chips that fall.
pub fn mine() -> Clip {
    let mut clip = thud(240.0, 110.0, 0.02);
    clip.add(&crack(611, 2500.0, 0.3, 0.009), 0.0, 1.1);
    let metal = ring(&[(1560.0, 0.5), (2390.0, 0.35), (3710.0, 0.2)], 0.035);
    clip.add(&metal, 0.001, 0.7);
    clip.add(&rubble(612, 0.16, 5), 0.05, 0.35);
    clip.faded()
}

/// Two taps of a hammer on the anvil, then the item is ready.
pub fn craft() -> Clip {
    let mut clip = Clip::silence(0.1);
    for (at, pitch, gain) in [(0.0, 1.0, 0.8), (0.13, 1.12, 1.0)] {
        let anvil = ring(
            &[
                (1050.0 * pitch, 0.5),
                (1710.0 * pitch, 0.35),
                (2930.0 * pitch, 0.2),
            ],
            0.045,
        );
        clip.add(&anvil, at, gain);
        clip.add(&thud(220.0, 120.0, 0.018), at, 0.7 * gain);
        clip.add(&crack(621, 1900.0, 0.3, 0.007), at, 0.6 * gain);
    }
    clip.add(&bell(86.0, 0.07), 0.27, 0.45);
    clip.faded()
}

pub fn window() -> Clip {
    let mut clip = whoosh(301, 0.13, 900.0, 3200.0, 0.3);
    clip.add(&thud(240.0, 150.0, 0.015), 0.05, 0.5);
    clip.faded()
}

pub fn button() -> Clip {
    let mut clip = bell(79.0, 0.022);
    clip.add(&crack(311, 2100.0, 0.4, 0.005), 0.0, 0.6);
    clip.faded()
}

pub fn error() -> Clip {
    let note = |pitch: f32| {
        let mut wave = Wave::default();
        Clip::new(0.09, move |t| {
            wave.triangle(hz(pitch)) * swell(t, 0.09, 0.2)
        })
    };
    let mut clip = note(55.0);
    clip.add(&note(51.0), 0.09, 1.0);
    clip.faded()
}
