//! Optional cat sounds (off by default), synthesized in memory: no audio assets ship with the
//! app. Played through `PlaySoundW(SND_MEMORY | SND_ASYNC)`, which mixes nothing and needs no
//! device handles; a one-shot simply interrupts the purr loop.

use pet_core::{BehaviorConfig, SoundCue};
use windows::core::PCWSTR;
use windows::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_LOOP, SND_MEMORY, SND_NODEFAULT};

const RATE: u32 = 22_050;

pub struct SoundPlayer {
    volume: f32,
    purr: Vec<u8>,
    chirp: Vec<u8>,
    meow: Vec<u8>,
    purring: bool,
}

impl Default for SoundPlayer {
    fn default() -> Self {
        Self {
            volume: -1.0,
            purr: Vec::new(),
            chirp: Vec::new(),
            meow: Vec::new(),
            purring: false,
        }
    }
}

impl SoundPlayer {
    fn ensure(&mut self, volume: f32) {
        if (self.volume - volume).abs() > 0.01 || self.purr.is_empty() {
            self.volume = volume;
            self.purr = wav(&normalize(synth_purr(), 0.55), volume);
            self.chirp = wav(&normalize(synth_chirp(), 0.6), volume);
            self.meow = wav(&normalize(synth_meow(), 0.7), volume);
        }
    }

    pub fn handle(&mut self, cues: &[SoundCue], behaviors: &BehaviorConfig) {
        if !behaviors.sounds_enabled || behaviors.sound_volume <= 0.001 {
            if self.purring {
                self.stop();
            }
            return;
        }
        if cues.is_empty() {
            return;
        }
        self.ensure(behaviors.sound_volume);
        for cue in cues {
            match cue {
                SoundCue::PurrStart => {
                    self.play(&self.purr, true);
                    self.purring = true;
                }
                SoundCue::PurrStop => {
                    if self.purring {
                        self.stop();
                    }
                }
                SoundCue::Chirp => {
                    self.play(&self.chirp, false);
                    self.purring = false;
                }
                SoundCue::Meow => {
                    self.play(&self.meow, false);
                    self.purring = false;
                }
            }
        }
    }

    fn play(&self, buf: &[u8], looped: bool) {
        let mut flags = SND_MEMORY | SND_ASYNC | SND_NODEFAULT;
        if looped {
            flags |= SND_LOOP;
        }
        // SAFETY: the buffer lives in `self` until the next `ensure`/`stop`; a new PlaySoundW
        // call (or `stop`) always halts the previous sound before buffers are replaced.
        unsafe {
            let _ = PlaySoundW(PCWSTR(buf.as_ptr() as *const u16), None, flags);
        }
    }

    pub fn stop(&mut self) {
        unsafe {
            let _ = PlaySoundW(PCWSTR::null(), None, SND_MEMORY);
        }
        self.purring = false;
    }
}

impl Drop for SoundPlayer {
    fn drop(&mut self) {
        self.stop();
    }
}

struct Lcg(u32);
impl Lcg {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) as f32 / (1u32 << 24) as f32 * 2.0 - 1.0
    }
}

/// 1.25 s seamless purr loop: a 24 Hz rumble of filtered noise bursts riding a breath swell.
fn synth_purr() -> Vec<f32> {
    let n = (RATE as f32 * 1.25) as usize;
    let mut rng = Lcg(7);
    let mut lp = 0.0f32;
    let mut lp2 = 0.0f32;
    (0..n)
        .map(|i| {
            let t = i as f32 / RATE as f32;
            lp += (rng.next() - lp) * 0.06;
            lp2 += (lp - lp2) * 0.08;
            let pulse = (0.5 + 0.5 * (std::f32::consts::TAU * 24.0 * t).sin()).powi(3);
            let breath = 0.55 + 0.45 * (std::f32::consts::TAU * t / 1.25).sin();
            let body = (std::f32::consts::TAU * 48.0 * t).sin() * 0.25;
            (lp2 * 9.0 + body) * pulse * breath * 0.7
        })
        .collect()
}

/// Short rising trill.
fn synth_chirp() -> Vec<f32> {
    let dur = 0.2;
    let n = (RATE as f32 * dur) as usize;
    let mut phase = 0.0f32;
    (0..n)
        .map(|i| {
            let u = i as f32 / n as f32;
            let f = 900.0 + 900.0 * u * u + 60.0 * (u * 70.0).sin();
            phase += std::f32::consts::TAU * f / RATE as f32;
            let env = (u * 12.0).min(1.0) * (1.0 - u).powf(1.6);
            (phase.sin() * 0.7 + (2.0 * phase).sin() * 0.25) * env * 0.8
        })
        .collect()
}

/// "Mrrow": pitch rises then falls while the vowel opens (harmonic weights shift).
fn synth_meow() -> Vec<f32> {
    let dur = 0.62;
    let n = (RATE as f32 * dur) as usize;
    let mut phase = 0.0f32;
    (0..n)
        .map(|i| {
            let u = i as f32 / n as f32;
            let f = 480.0 + 260.0 * (u * std::f32::consts::PI).sin() - 80.0 * u;
            phase += std::f32::consts::TAU * f / RATE as f32;
            let open = (u * std::f32::consts::PI).sin();
            let mut s = 0.0;
            for k in 1..=6 {
                let kf = k as f32;
                // Formant-ish weighting: "m" (dark) at start, "ow" (bright) in the middle
                let w = (1.0 / kf) * (1.0 + open * (kf - 1.0) * 0.35);
                s += (kf * phase).sin() * w;
            }
            let env = (u * 8.0).min(1.0) * (1.0 - u).powf(1.3);
            s * env * 0.35
        })
        .collect()
}

/// Scale to a fixed peak so every cue sits at a consistent, gentle loudness.
fn normalize(mut s: Vec<f32>, peak: f32) -> Vec<f32> {
    let m = s.iter().fold(0.0f32, |m, v| m.max(v.abs()));
    if m > 1e-6 {
        let g = peak / m;
        s.iter_mut().for_each(|v| *v *= g);
    }
    s
}

/// 16-bit mono PCM RIFF/WAVE.
fn wav(samples: &[f32], volume: f32) -> Vec<u8> {
    let data_len = samples.len() as u32 * 2;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&RATE.to_le_bytes());
    out.extend_from_slice(&(RATE * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    let gain = volume.clamp(0.0, 1.0);
    for &s in samples {
        let v = (s * gain).clamp(-1.0, 1.0);
        out.extend_from_slice(&((v * 32_000.0) as i16).to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synthesized_sounds_are_valid_bounded_wavs() {
        for (name, raw) in [("purr", synth_purr()), ("chirp", synth_chirp()), ("meow", synth_meow())] {
            assert!(!raw.is_empty(), "{name}");
            assert!(raw.iter().all(|v| v.is_finite()), "{name}");
            let s = normalize(raw, 0.6);
            let peak = s.iter().fold(0.0f32, |m, v| m.max(v.abs()));
            assert!((peak - 0.6).abs() < 1e-3, "{name} peak {peak}");
            let w = wav(&s, 0.5);
            assert_eq!(&w[0..4], b"RIFF");
            assert_eq!(w.len(), 44 + s.len() * 2);
        }
        // The purr loop must be seamless: first and last samples nearly equal
        let p = normalize(synth_purr(), 0.55);
        assert!((p[0] - p[p.len() - 1]).abs() < 0.08);
    }
}
