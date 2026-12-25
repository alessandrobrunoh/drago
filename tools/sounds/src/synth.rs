//! Waves, filters and echoes from which every sound is made.

use std::f32::consts::{PI, TAU};

/// Samples per second: enough for these sounds, and half the size of a CD.
pub const RATE: f32 = 22050.0;

/// Frequency of a note, counted in semitones with the A of 440 Hz at 69.
pub fn hz(note: f32) -> f32 {
    440.0 * 2.0_f32.powf((note - 69.0) / 12.0)
}

/// Value that goes from a limit to the other, by ratio: good for frequencies.
pub fn glide(from: f32, to: f32, part: f32) -> f32 {
    from * (to / from).powf(part.clamp(0.0, 1.0))
}

/// Quick start and slow, exponential end.
pub fn pluck(t: f32, attack: f32, decay: f32) -> f32 {
    if t < 0.0 {
        0.0
    } else if t < attack {
        t / attack
    } else {
        (-(t - attack) / decay).exp()
    }
}

/// Goes up to 1 at `peak`, a part of the whole, and back to silence.
pub fn swell(t: f32, seconds: f32, peak: f32) -> f32 {
    let part = (t / seconds).clamp(0.0, 1.0);
    let part = if part < peak {
        part / peak
    } else {
        (1.0 - part) / (1.0 - peak)
    };
    (part * PI / 2.0).sin().powi(2)
}

pub struct Rng(u32);

impl Rng {
    pub fn new(seed: u32) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9) | 1)
    }

    /// From 0 to 1.
    pub fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32
    }

    pub fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.unit()
    }

    /// From -1 to 1.
    pub fn noise(&mut self) -> f32 {
        self.unit() * 2.0 - 1.0
    }
}

/// A wave whose frequency can change at every sample.
#[derive(Default)]
pub struct Wave(f32);

impl Wave {
    /// Moves forward and returns the position in the cycle, from 0 to 1.
    fn step(&mut self, frequency: f32) -> f32 {
        self.0 = (self.0 + frequency / RATE).fract();
        self.0
    }

    pub fn sine(&mut self, frequency: f32) -> f32 {
        (self.step(frequency) * TAU).sin()
    }

    pub fn triangle(&mut self, frequency: f32) -> f32 {
        let part = (self.step(frequency) + 0.25).fract();
        4.0 * (part - 0.5).abs() - 1.0
    }

    pub fn saw(&mut self, frequency: f32) -> f32 {
        let size = frequency / RATE;
        let part = self.step(frequency);
        2.0 * part - 1.0 - smooth_step(part, size)
    }
}

/// Rounds the jump of a wave: a sharp one would sound like another, wrong note.
fn smooth_step(part: f32, size: f32) -> f32 {
    if part < size {
        let x = part / size;
        2.0 * x - x * x - 1.0
    } else if part > 1.0 - size {
        let x = (part - 1.0) / size;
        x * x + 2.0 * x + 1.0
    } else {
        0.0
    }
}

/// Filter with low, middle and high outputs, whose frequency can change.
#[derive(Default)]
pub struct Filter {
    low: f32,
    band: f32,
}

pub struct Bands {
    pub low: f32,
    pub middle: f32,
    pub high: f32,
}

impl Filter {
    /// `narrow` goes from 0, a gentle filter, to 1, which almost whistles.
    pub fn pass(&mut self, input: f32, frequency: f32, narrow: f32) -> Bands {
        let g = (PI * frequency.clamp(10.0, RATE * 0.45) / RATE).tan();
        let k = 2.0 - 1.9 * narrow.clamp(0.0, 1.0);
        let high = (input - (k + g) * self.band - self.low) / (1.0 + g * (g + k));
        let middle = g * high + self.band;
        let low = g * middle + self.low;
        self.band = g * high + middle;
        self.low = g * middle + low;
        Bands { low, middle, high }
    }
}

/// A piece of sound.
#[derive(Clone, Debug)]
pub struct Clip(Vec<f32>);

impl Clip {
    /// Computes every sample from its time.
    pub fn new(seconds: f32, mut sample: impl FnMut(f32) -> f32) -> Self {
        let count = (seconds * RATE) as usize;
        Self(
            (0..count)
                .map(|index| sample(index as f32 / RATE))
                .collect(),
        )
    }

    pub fn silence(seconds: f32) -> Self {
        Self::new(seconds, |_| 0.0)
    }

    pub fn samples(&self) -> &[f32] {
        &self.0
    }

    pub fn seconds(&self) -> f32 {
        self.0.len() as f32 / RATE
    }

    /// Adds another clip from a given second, making room for it when needed.
    pub fn add(&mut self, other: &Self, at: f32, gain: f32) {
        let start = (at * RATE) as usize;
        let end = start + other.0.len();
        if self.0.len() < end {
            self.0.resize(end, 0.0);
        }
        for (own, new) in self.0[start..].iter_mut().zip(&other.0) {
            *own += new * gain;
        }
    }

    /// Like [`Self::add`], but what goes past the end comes back at the start.
    pub fn add_around(&mut self, other: &Self, at: f32, gain: f32) {
        let start = (at * RATE) as usize;
        let count = self.0.len();
        for (index, new) in other.0.iter().enumerate() {
            self.0[(start + index) % count] += new * gain;
        }
    }

    /// Pushes the sound against a soft limit: louder and rougher.
    pub fn drive(mut self, amount: f32) -> Self {
        for sample in &mut self.0 {
            *sample = (*sample * amount).tanh();
        }
        self
    }

    /// Adds the echo of a room. The clip becomes longer by `tail` seconds.
    pub fn echo(mut self, tail: f32, gain: f32) -> Self {
        self.0.resize(self.0.len() + (tail * RATE) as usize, 0.0);
        let wet = reverb(&self.0, tail);
        for (own, wet) in self.0.iter_mut().zip(wet) {
            *own += wet * gain;
        }
        self
    }

    /// Echo of a loop: the end is heard again at the start.
    pub fn echo_around(mut self, tail: f32, gain: f32) -> Self {
        let count = self.0.len();
        let mut twice = self.0.clone();
        twice.extend_from_slice(&self.0);
        let wet = reverb(&twice, tail);
        for (own, wet) in self.0.iter_mut().zip(&wet[count..]) {
            *own += wet * gain;
        }
        self
    }

    /// Cuts the end and mixes it into the start, to repeat without a click.
    pub fn looped(mut self, seconds: f32) -> Self {
        let blend = (seconds * RATE) as usize;
        let count = self.0.len() - blend;
        for index in 0..blend {
            let part = index as f32 / blend as f32;
            let tail = self.0[count + index];
            self.0[index] = self.0[index] * part.sqrt() + tail * (1.0 - part).sqrt();
        }
        self.0.truncate(count);
        self
    }

    fn peak(&self) -> f32 {
        self.0.iter().fold(0.0, |top, sample| top.max(sample.abs()))
    }

    /// Sets the loudest point.
    pub fn normalized(mut self, peak: f32) -> Self {
        let top = self.peak();
        if top > 0.0 {
            for sample in &mut self.0 {
                *sample *= peak / top;
            }
        }
        self
    }

    /// Cuts the end that nobody would hear and adds short fades at both ends,
    /// for sounds that are not repeated.
    pub fn faded(mut self) -> Self {
        let limit = self.peak() * 0.006;
        let heard = self.0.iter().rposition(|sample| sample.abs() > limit);
        self.0.truncate(heard.map_or(0, |last| last + 1));
        let middle = self.0.iter().sum::<f32>() / self.0.len() as f32;
        let (first, last) = ((0.002 * RATE) as usize, (0.03 * RATE) as usize);
        let count = self.0.len();
        for (index, sample) in self.0.iter_mut().enumerate() {
            let start = index as f32 / first as f32;
            let end = (count - 1 - index) as f32 / last as f32;
            *sample = (*sample - middle) * start.min(end).min(1.0);
        }
        self
    }
}

/// Many delays of different lengths, as between the walls of a cave.
fn reverb(dry: &[f32], tail: f32) -> Vec<f32> {
    const WALLS: [f32; 6] = [0.0297, 0.0371, 0.0411, 0.0437, 0.0531, 0.0613];
    const SCATTER: [f32; 2] = [0.0050, 0.0017];
    let mut wet = vec![0.0; dry.len()];
    for wall in WALLS {
        let delay = (wall * RATE) as usize;
        // Each bounce loses what is needed to be gone at the end of the tail.
        let keep = 0.001_f32.powf(wall / tail);
        let mut line = vec![0.0; delay];
        let mut soft = 0.0;
        for (index, sample) in dry.iter().enumerate() {
            let old = line[index % delay];
            // High notes die first.
            soft += (old - soft) * 0.55;
            line[index % delay] = sample + soft * keep;
            wet[index] += old / WALLS.len() as f32;
        }
    }
    for time in SCATTER {
        let delay = (time * RATE) as usize;
        let mut line = vec![0.0; delay];
        for (index, sample) in wet.iter_mut().enumerate() {
            let old = line[index % delay];
            let new = *sample + old * 0.6;
            line[index % delay] = new;
            *sample = old - new * 0.6;
        }
    }
    wet
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How many times the wave crosses zero going up, in one second.
    fn pitch(clip: &Clip) -> usize {
        let samples = clip.samples();
        samples
            .windows(2)
            .filter(|pair| pair[0] <= 0.0 && pair[1] > 0.0)
            .count()
    }

    #[test]
    fn waves_have_the_right_pitch() {
        let mut wave = Wave::default();
        assert!(pitch(&Clip::new(1.0, |_| wave.sine(440.0))).abs_diff(440) <= 1);
        let mut wave = Wave::default();
        assert!(pitch(&Clip::new(1.0, |_| wave.saw(220.0))).abs_diff(220) <= 1);
        assert!((hz(57.0) - 220.0).abs() < 0.01);
    }

    #[test]
    fn a_low_pass_removes_high_notes() {
        let power = |clip: &Clip| clip.samples().iter().map(|s| s * s).sum::<f32>();
        let mut wave = Wave::default();
        let high = Clip::new(0.5, |_| wave.sine(5000.0));
        let (mut wave, mut filter) = (Wave::default(), Filter::default());
        let low = Clip::new(0.5, |_| filter.pass(wave.sine(5000.0), 400.0, 0.3).low);
        assert!(power(&low) < power(&high) * 0.01);
    }

    #[test]
    fn an_echo_fades_away() {
        let clip = Clip::new(0.05, |t| if t < 0.01 { 1.0 } else { 0.0 }).echo(1.0, 0.5);
        let end = &clip.samples()[clip.samples().len() - 200..];
        assert!(end.iter().all(|sample| sample.abs() < 0.01));
    }
}
