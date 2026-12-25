//! Two pieces of music that repeat without a break: the journey and the dragon.

use super::synth::{Clip, Filter, RATE, Rng, Wave, hz, pluck, swell};

const BEATS: usize = 4;

/// Where notes are written. What rings past the end is heard at the start.
struct Score {
    clip: Clip,
    beat: f32,
}

impl Score {
    fn new(bars: usize, beats_per_minute: f32) -> Self {
        let beat = 60.0 / beats_per_minute;
        Self {
            clip: Clip::silence(beat * (bars * BEATS) as f32),
            beat,
        }
    }

    fn put(&mut self, sound: &Clip, bar: usize, beat: f32, gain: f32) {
        let at = ((bar * BEATS) as f32 + beat) * self.beat;
        self.clip.add_around(sound, at, gain);
    }
}

/// String plucked by a finger: noise that goes round and loses its high notes.
fn lute(note: f32, seconds: f32) -> Clip {
    let delay = (RATE / hz(note)).round() as usize;
    let mut rng = Rng::new(note as u32 * 7 + 3);
    let mut line: Vec<f32> = (0..delay).map(|_| rng.noise()).collect();
    // A softer finger: the first noise is not so bright.
    for index in 1..delay {
        line[index] = (line[index] + line[index - 1]) * 0.5;
    }
    let mut at = 0;
    Clip::new(seconds, |t| {
        let next = (at + 1) % delay;
        let sample = line[at];
        line[at] = (sample + line[next]) * 0.4985;
        at = next;
        sample * (1.0 - t / seconds).min(1.0) * (t / 0.003).min(1.0)
    })
}

/// Held notes under everything else.
fn strings(notes: &[f32], seconds: f32, bright: f32) -> Clip {
    let mut clip = Clip::silence(seconds);
    for &note in notes {
        for shift in [-0.07, 0.06] {
            let mut wave = Wave::default();
            let mut filter = Filter::default();
            let voice = Clip::new(seconds, |t| {
                let tone = wave.saw(hz(note + shift));
                let edge = (t / 0.35).min((seconds - t) / 0.45).clamp(0.0, 1.0);
                filter.pass(tone, bright, 0.1).low * edge
            });
            clip.add(&voice, 0.0, 0.5);
        }
    }
    clip
}

/// Breathy flute with a little vibrato on long notes.
fn flute(note: f32, seconds: f32) -> Clip {
    let (mut wave, mut octave) = (Wave::default(), Wave::default());
    let mut rng = Rng::new(note as u32 * 13 + 5);
    let mut breath = Filter::default();
    Clip::new(seconds + 0.12, |t| {
        let sway = (t * 31.0).sin() * 0.16 * (t / 0.4).min(1.0);
        let pitch = hz(note + sway);
        let air = breath.pass(rng.noise(), pitch * 2.0, 0.6).middle * 0.12;
        let edge = (t / 0.05).min((seconds + 0.12 - t) / 0.12).clamp(0.0, 1.0);
        (wave.triangle(pitch) + octave.sine(pitch * 2.0) * 0.18 + air) * edge
    })
}

fn bass(note: f32, seconds: f32) -> Clip {
    let (mut a, mut b) = (Wave::default(), Wave::default());
    Clip::new(seconds, |t| {
        let edge = (t / 0.01).min((seconds - t) / 0.08).clamp(0.0, 1.0);
        (a.triangle(hz(note)) + b.sine(hz(note)) * 0.6) * edge * (-t / 1.6).exp()
    })
}

pub fn explore() -> Clip {
    const BARS: usize = 16;
    // Root of the bass and notes of the chord: a calm walk in A minor.
    const CHORDS: [(f32, [f32; 3]); 8] = [
        (45.0, [57.0, 60.0, 64.0]), // Am
        (41.0, [57.0, 60.0, 65.0]), // F
        (48.0, [55.0, 60.0, 64.0]), // C
        (43.0, [55.0, 59.0, 62.0]), // G
        (45.0, [57.0, 60.0, 64.0]), // Am
        (38.0, [57.0, 62.0, 65.0]), // Dm
        (41.0, [57.0, 60.0, 65.0]), // F
        (40.0, [56.0, 59.0, 64.0]), // E
    ];
    // Bar, beat, length in beats and note.
    const MELODY: [(usize, f32, f32, f32); 26] = [
        (4, 0.0, 1.5, 76.0),
        (4, 1.5, 0.5, 74.0),
        (4, 2.0, 2.0, 72.0),
        (5, 0.0, 1.5, 74.0),
        (5, 1.5, 0.5, 72.0),
        (5, 2.0, 2.0, 69.0),
        (6, 0.0, 1.0, 69.0),
        (6, 1.0, 1.0, 72.0),
        (6, 2.0, 2.0, 77.0),
        (7, 0.0, 3.0, 76.0),
        (8, 0.0, 1.0, 81.0),
        (8, 1.0, 1.0, 79.0),
        (8, 2.0, 2.0, 76.0),
        (9, 0.0, 1.5, 77.0),
        (9, 1.5, 0.5, 76.0),
        (9, 2.0, 2.0, 72.0),
        (10, 0.0, 1.0, 76.0),
        (10, 1.0, 1.0, 74.0),
        (10, 2.0, 2.0, 72.0),
        (11, 0.0, 3.0, 74.0),
        (12, 0.0, 1.5, 72.0),
        (12, 1.5, 0.5, 74.0),
        (12, 2.0, 2.0, 76.0),
        (13, 0.0, 2.0, 74.0),
        (13, 2.0, 2.0, 69.0),
        (14, 0.0, 3.5, 72.0),
    ];
    let mut score = Score::new(BARS, 88.0);
    let beat = score.beat;
    for bar in 0..BARS {
        let (root, chord) = CHORDS[bar % CHORDS.len()];
        score.put(&strings(&chord, beat * 4.4, 700.0), bar, 0.0, 0.11);
        score.put(&bass(root, beat * 2.4), bar, 0.0, 0.42);
        score.put(&bass(root + 7.0, beat * 1.4), bar, 2.5, 0.24);
        // The fingers go up and down the chord.
        let steps = [0, 1, 2, 3, 2, 1, 2, 1];
        for (index, step) in steps.into_iter().enumerate() {
            let note = if step == 3 {
                chord[0] + 12.0
            } else {
                chord[step]
            };
            let gain = if index % 4 == 0 { 0.62 } else { 0.45 };
            score.put(&lute(note, 1.4), bar, index as f32 * 0.5, gain);
        }
        // High answers where the flute is silent.
        if !(4..15).contains(&bar) {
            for (beat, note) in [(1.0, chord[2] + 12.0), (3.0, chord[1] + 12.0)] {
                score.put(&lute(note, 1.6), bar, beat, 0.4);
            }
        }
    }
    for (bar, at, length, note) in MELODY {
        score.put(&flute(note, length * beat * 0.95), bar, at, 0.24);
    }
    score.clip.echo_around(1.6, 0.4)
}

/// Large drum, hit with both hands.
fn drum() -> Clip {
    let mut wave = Wave::default();
    let mut rng = Rng::new(501);
    let mut skin = Filter::default();
    Clip::new(0.5, |t| {
        let note = 48.0 + 75.0 * (-t / 0.03).exp();
        let slap = skin.pass(rng.noise(), 900.0, 0.2).middle * pluck(t, 0.001, 0.02);
        wave.sine(note) * pluck(t, 0.002, 0.11) + slap * 0.5
    })
}

fn snare() -> Clip {
    let mut wave = Wave::default();
    let mut rng = Rng::new(511);
    let mut wires = Filter::default();
    Clip::new(0.3, |t| {
        let noise = wires.pass(rng.noise(), 2100.0, 0.05).middle;
        noise * pluck(t, 0.001, 0.05) + wave.sine(190.0) * pluck(t, 0.001, 0.03) * 0.6
    })
}

fn shaker() -> Clip {
    let mut rng = Rng::new(521);
    let mut filter = Filter::default();
    Clip::new(0.07, |t| {
        filter.pass(rng.noise(), 6000.0, 0.1).high * swell(t, 0.07, 0.2)
    })
}

/// Bow that bites the string.
fn cello(note: f32, seconds: f32) -> Clip {
    let (mut a, mut b) = (Wave::default(), Wave::default());
    let mut filter = Filter::default();
    Clip::new(seconds, |t| {
        let tone = a.saw(hz(note)) + b.saw(hz(note) * 1.006);
        let bite = 500.0 + 1500.0 * (-t / 0.05).exp();
        let edge = (t / 0.006).min((seconds - t) / 0.03).clamp(0.0, 1.0);
        filter.pass(tone, bite, 0.3).low * edge
    })
}

fn horn(note: f32, seconds: f32) -> Clip {
    let (mut a, mut b) = (Wave::default(), Wave::default());
    let mut filter = Filter::default();
    Clip::new(seconds, |t| {
        let tone = a.saw(hz(note)) + b.saw(hz(note + 0.08));
        let edge = (t / 0.06).min((seconds - t) / 0.1).clamp(0.0, 1.0);
        filter.pass(tone, 350.0 + 1300.0 * edge, 0.25).low * edge
    })
}

pub fn boss() -> Clip {
    const BARS: usize = 16;
    // D minor with a dark second step, to keep it uneasy.
    const ROOTS: [f32; 16] = [
        38.0, 38.0, 34.0, 36.0, 38.0, 38.0, 39.0, 33.0, 38.0, 41.0, 34.0, 36.0, 43.0, 41.0, 39.0,
        33.0,
    ];
    const MELODY: [(usize, f32, f32, f32); 22] = [
        (4, 0.0, 1.5, 62.0),
        (4, 1.5, 0.5, 65.0),
        (4, 2.0, 2.0, 69.0),
        (5, 0.0, 1.5, 68.0),
        (5, 1.5, 0.5, 65.0),
        (5, 2.0, 2.0, 62.0),
        (6, 0.0, 2.0, 63.0),
        (6, 2.0, 2.0, 67.0),
        (7, 0.0, 3.5, 64.0),
        (8, 0.0, 1.5, 74.0),
        (8, 1.5, 0.5, 72.0),
        (8, 2.0, 2.0, 69.0),
        (9, 0.0, 1.5, 72.0),
        (9, 1.5, 0.5, 69.0),
        (9, 2.0, 2.0, 65.0),
        (10, 0.0, 2.0, 70.0),
        (10, 2.0, 2.0, 65.0),
        (11, 0.0, 3.5, 67.0),
        (12, 0.0, 4.0, 70.0),
        (13, 0.0, 4.0, 72.0),
        (14, 0.0, 4.0, 75.0),
        (15, 0.0, 3.5, 73.0),
    ];
    let mut score = Score::new(BARS, 138.0);
    let beat = score.beat;
    let (drum, snare, shaker) = (drum(), snare(), shaker());
    for (bar, root) in ROOTS.into_iter().enumerate() {
        // Eight short strokes: the note, its octave and the fifth.
        for (index, shift) in [0.0, 0.0, 12.0, 0.0, 0.0, 7.0, 12.0, 7.0]
            .into_iter()
            .enumerate()
        {
            let at = index as f32 * 0.5;
            let gain = if index % 4 == 0 { 0.36 } else { 0.27 };
            score.put(&cello(root + shift, beat * 0.42), bar, at, gain);
            score.put(&shaker, bar, at, 0.08);
            score.put(&shaker, bar, at + 0.25, 0.04);
        }
        for at in [0.0, 1.5, 2.0] {
            score.put(&drum, bar, at, 0.8);
        }
        for at in [1.0, 3.0] {
            score.put(&snare, bar, at, 0.3);
        }
        if bar % 4 == 3 {
            for step in 0..6 {
                let gain = 0.3 + step as f32 * 0.09;
                score.put(&drum, bar, 2.5 + step as f32 * 0.25, gain);
            }
        }
        let chord = [root + 24.0, root + 27.0, root + 31.0];
        score.put(&strings(&chord, beat * 4.2, 1100.0), bar, 0.0, 0.07);
    }
    for (bar, at, length, note) in MELODY {
        let seconds = length * beat * 0.95;
        score.put(&horn(note, seconds), bar, at, 0.17);
        score.put(&horn(note - 12.0, seconds), bar, at, 0.12);
    }
    score.clip.echo_around(0.9, 0.28).drive(1.25)
}
