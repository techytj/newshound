//! All the sounds, made from scratch: pencil on paper, a sheet landing, a desk bell.
use crate::puzzle::Rng;
use macroquad::audio::{load_sound_from_bytes, play_sound, PlaySoundParams, Sound};

const SR: f32 = 44100.0;
const TAU: f32 = std::f32::consts::TAU;

fn wav(secs: f32, f: impl FnMut(f32, f32) -> f32) -> Vec<u8> {
    wav_at(SR, secs, f)
}
/// (the long ones are made at half the rate, or the game would be slow to open on a phone)
fn wav_at(rate: f32, secs: f32, mut f: impl FnMut(f32, f32) -> f32) -> Vec<u8> {
    let n = (secs * rate) as u32;
    let mut rng = Rng::new(7);
    let mut b: Vec<u8> = Vec::with_capacity(44 + n as usize * 2);
    b.extend(b"RIFF");
    b.extend((36 + n * 2).to_le_bytes());
    b.extend(b"WAVEfmt ");
    b.extend(16u32.to_le_bytes());
    b.extend([1, 0, 1, 0]);
    b.extend((rate as u32).to_le_bytes());
    b.extend((rate as u32 * 2).to_le_bytes());
    b.extend([2, 0, 16, 0]);
    b.extend(b"data");
    b.extend((n * 2).to_le_bytes());
    for i in 0..n {
        let white = rng.below(65536) as f32 / 32768.0 - 1.0;
        let t = i as f32 / rate;
        let fade = ((secs - t) / 0.01).min(1.0).min(t / 0.002);
        let v = ((f(t, white) * fade).clamp(-1.0, 1.0) * 32000.0) as i16;
        b.extend(v.to_le_bytes());
    }
    b
}

pub struct Sounds {
    pub scratch: Sound,
    pub tick: Sound,
    pub paper: Sound,
    pub bell: Sound,
    pub thud: Sound,
    /// ten notes going up, one for each letter
    pub notes: Vec<Sound>,
    pub fanfare: Sound,
    pub pop: Sound,
}

impl Sounds {
    pub async fn load() -> Self {
        let (mut lo, mut hi) = (0.0f32, 0.0f32);
        let scratch = wav(0.55, |t, w| {
            // two strokes round the word: brightness follows the speed of the hand
            let v = (t * 5.7).sin().abs() * (1.0 - t / 0.6);
            lo += (w - lo) * (0.18 + 0.25 * v);
            hi += (lo - hi) * 0.06;
            (lo - hi) * v * 0.55
        });
        let mut l2 = 0.0f32;
        let tick = wav(0.05, |t, w| {
            l2 += (w - l2) * 0.35;
            l2 * (-t * 130.0).exp() * 0.5
        });
        let (mut l3, mut h3) = (0.0f32, 0.0f32);
        let paper = wav(0.75, |t, w| {
            let swish = (t / 0.32).min(1.0).powi(2) * (-(t - 0.32).max(0.0) * 9.0).exp();
            let crackle = 0.6 + 0.4 * (t * 61.0).sin() * (t * 37.0).sin();
            l3 += (w - l3) * (0.06 + 0.22 * swish);
            h3 += (l3 - h3) * 0.02;
            (l3 - h3) * swish * crackle * 0.75
        });
        let ring = |t: f32| -> f32 {
            if t < 0.0 {
                return 0.0;
            }
            let parts = [(2093.0f32, 1.0f32, 2.2f32), (4198.0, 0.45, 3.6), (5640.0, 0.30, 5.0), (8410.0, 0.16, 8.0), (1046.5, 0.18, 2.4)];
            parts.iter().map(|&(f, a, d)| (t * f * TAU).sin() * a * (-t * d).exp()).sum()
        };
        let bell = wav(2.4, |t, _| (ring(t) + 0.8 * ring(t - 0.19)) * 0.17);
        let thud = wav(0.16, |t, _| (t * TAU * (150.0 - 380.0 * t)).sin() * (-t * 34.0).exp() * 0.45);
        // a little glockenspiel
        let notes = [523.25f32, 587.33, 659.26, 783.99, 880.0, 1046.5, 1174.66, 1318.51, 1567.98, 1760.0].map(|f| {
            wav_at(SR / 2.0, 0.8, |t, _| [(1.0f32, 1.0f32, 5.0f32), (2.76, 0.35, 11.0), (5.4, 0.15, 20.0)].iter().map(|&(k, a, d)| (t * f * k * TAU).sin() * a * (-t * d).exp()).sum::<f32>() * 0.26)
        });
        // the town band, stood up for the occasion: when, how long, and the chord
        const BAND: [(f32, f32, [f32; 3]); 6] = [
            (0.00, 0.13, [392.0, 329.63, 261.63]),
            (0.16, 0.13, [392.0, 329.63, 261.63]),
            (0.32, 0.13, [392.0, 329.63, 261.63]),
            (0.48, 0.42, [523.25, 392.0, 329.63]),
            (0.96, 0.24, [440.0, 349.23, 261.63]),
            (1.24, 1.90, [659.26, 523.25, 392.0]),
        ];
        let mut air = 0.0f32;
        let fanfare = wav_at(SR / 2.0, 3.3, |t, w| {
            let mut v = 0.0;
            for (at, long, chord) in BAND {
                let q = t - at;
                if q < 0.0 || q > long + 0.12 {
                    continue;
                }
                let env = (q / 0.025).min(1.0) * ((long + 0.12 - q) / 0.12).min(1.0) * (0.72 + 0.28 * (-q * 5.0).exp());
                for f in chord {
                    let f = f * (1.0 + 0.0035 * (q * 34.0).sin() * (q * 2.0).min(1.0));
                    // brass is brighter at the start of a note
                    let bright = 0.45 + 0.35 * (-q * 6.0).exp();
                    let mut a = 1.0;
                    for k in 1..=5 {
                        v += (q * f * k as f32 * TAU).sin() * a * env * 0.085;
                        a *= bright;
                    }
                }
            }
            // and a cymbal on the last chord
            air += (w - air) * 0.55;
            let q = t - 1.24;
            v + if q > 0.0 { (w - air) * (-q * 3.2).exp() * 0.20 } else { 0.0 }
        });
        let mut low = 0.0f32;
        let pop = wav_at(SR / 2.0, 1.0, |t, w| {
            low += (w - low) * 0.10;
            let boom = low * (-t * 9.0).exp() * 2.2 + (t * TAU * (90.0 - 40.0 * t)).sin() * (-t * 11.0).exp() * 0.5;
            let spark = if w > 0.97 { w } else { 0.0 } * (t * 5.0).min(1.0) * (-t * 4.0).exp();
            boom * 0.6 + spark * 0.35
        });
        async fn load(b: Vec<u8>) -> Sound {
            load_sound_from_bytes(&b).await.expect("sound")
        }
        let mut scale = vec![];
        for n in notes {
            scale.push(load(n).await);
        }
        Sounds { notes: scale, fanfare: load(fanfare).await, pop: load(pop).await, scratch: load(scratch).await, tick: load(tick).await, paper: load(paper).await, bell: load(bell).await, thud: load(thud).await }
    }
}

pub fn play(s: &Sound, on: bool) {
    if on {
        play_sound(s, PlaySoundParams { looped: false, volume: 0.6 });
    }
}
