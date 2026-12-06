//! Procedurally generated retro sound effects.
//!
//! The game ships without audio files: every effect is synthesised as an
//! in-memory 16-bit mono WAV and handed to macroquad's audio loader.

use macroquad::audio::{PlaySoundParams, Sound, load_sound_from_bytes, play_sound};
use std::f32::consts::TAU;

const SAMPLE_RATE: u32 = 22_050;

pub struct Sfx {
    shoot: Option<Sound>,
    invader_hit: Option<Sound>,
    player_hit: Option<Sound>,
    level_clear: Option<Sound>,
    game_over: Option<Sound>,
    march: Vec<Option<Sound>>,
    march_step: usize,
    muted: bool,
}

impl Sfx {
    pub async fn new() -> Self {
        let march = vec![
            load(&note(150.0, 0.075, 0.22)).await,
            load(&note(135.0, 0.075, 0.22)).await,
            load(&note(120.0, 0.075, 0.22)).await,
            load(&note(105.0, 0.075, 0.22)).await,
        ];

        Self {
            shoot: load(&sweep(1400.0, 380.0, 0.12, 0.3, true, 1.3)).await,
            invader_hit: load(&explosion(0.22, 0.7)).await,
            player_hit: load(&sweep(360.0, 55.0, 0.6, 0.45, false, 1.4)).await,
            level_clear: load(&arpeggio(&[523.25, 659.25, 783.99, 1046.5], 0.09, 0.35)).await,
            game_over: load(&arpeggio(&[392.0, 329.63, 261.63, 196.0], 0.18, 0.35)).await,
            march,
            march_step: 0,
            muted: false,
        }
    }

    pub fn shoot(&self) {
        self.play(self.shoot.as_ref(), 0.7);
    }

    pub fn invader_hit(&self) {
        self.play(self.invader_hit.as_ref(), 0.8);
    }

    pub fn player_hit(&self) {
        self.play(self.player_hit.as_ref(), 0.9);
    }

    pub fn level_clear(&self) {
        self.play(self.level_clear.as_ref(), 0.8);
    }

    pub fn game_over(&self) {
        self.play(self.game_over.as_ref(), 0.9);
    }

    /// The classic four-note descending marching tone.
    pub fn march(&mut self) {
        if self.muted || self.march.is_empty() {
            return;
        }
        let index = self.march_step % self.march.len();
        play(self.march[index].as_ref(), 0.55);
        self.march_step = self.march_step.wrapping_add(1);
    }

    pub fn toggle_mute(&mut self) -> bool {
        self.muted = !self.muted;
        self.muted
    }

    pub fn muted(&self) -> bool {
        self.muted
    }

    fn play(&self, sound: Option<&Sound>, volume: f32) {
        if !self.muted {
            play(sound, volume);
        }
    }
}

fn play(sound: Option<&Sound>, volume: f32) {
    if let Some(sound) = sound {
        play_sound(
            sound,
            PlaySoundParams {
                looped: false,
                volume,
            },
        );
    }
}

async fn load(bytes: &[u8]) -> Option<Sound> {
    load_sound_from_bytes(bytes).await.ok()
}

/// Wrap raw mono samples into a minimal 16-bit PCM WAV container.
fn wav(samples: &[f32]) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + samples.len() * 2);

    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes()); // fmt chunk size
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    out.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes()); // byte rate
    out.extend_from_slice(&2u16.to_le_bytes()); // block align
    out.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());

    for &sample in samples {
        let value = (sample.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
        out.extend_from_slice(&value.to_le_bytes());
    }
    out
}

/// A square or sine tone gliding from `from` to `to`.
fn sweep(from: f32, to: f32, duration: f32, volume: f32, square: bool, decay: f32) -> Vec<u8> {
    let count = (SAMPLE_RATE as f32 * duration) as usize;
    let mut phase = 0.0f32;
    let mut samples = Vec::with_capacity(count);

    for i in 0..count {
        let t = i as f32 / count as f32;
        let freq = from + (to - from) * t;
        phase = (phase + freq / SAMPLE_RATE as f32).fract();
        let wave = if square {
            if phase < 0.5 { 1.0 } else { -1.0 }
        } else {
            (phase * TAU).sin()
        };
        samples.push(wave * (1.0 - t).powf(decay) * volume);
    }

    wav(&samples)
}

fn note(freq: f32, duration: f32, volume: f32) -> Vec<u8> {
    sweep(freq, freq, duration, volume, true, 0.45)
}

/// Sequence of square-wave notes, used for jingles.
fn arpeggio(freqs: &[f32], note_duration: f32, volume: f32) -> Vec<u8> {
    let count = (SAMPLE_RATE as f32 * note_duration) as usize;
    let mut samples = Vec::with_capacity(count * freqs.len());

    for &freq in freqs {
        let mut phase = 0.0f32;
        for i in 0..count {
            let t = i as f32 / count as f32;
            phase = (phase + freq / SAMPLE_RATE as f32).fract();
            let wave = if phase < 0.5 { 1.0 } else { -1.0 };
            let attack = (t / 0.06).min(1.0);
            let env = attack * (1.0 - t).powf(0.8) * volume;
            samples.push(wave * env);
        }
    }

    wav(&samples)
}

/// Filtered noise plus a low thump for explosions.
fn explosion(duration: f32, volume: f32) -> Vec<u8> {
    let count = (SAMPLE_RATE as f32 * duration) as usize;
    let mut samples = Vec::with_capacity(count);
    let mut noise_state: u32 = 0x1234_5678;
    let mut lowpass = 0.0f32;
    let mut phase = 0.0f32;

    for i in 0..count {
        noise_state ^= noise_state << 13;
        noise_state ^= noise_state >> 17;
        noise_state ^= noise_state << 5;
        let white = (noise_state as f32 / u32::MAX as f32) * 2.0 - 1.0;
        lowpass = lowpass * 0.6 + white * 0.4;

        phase = (phase + 85.0 / SAMPLE_RATE as f32).fract();
        let thump = (phase * TAU).sin();

        let t = i as f32 / count as f32;
        let env = (1.0 - t).powf(2.2);
        samples.push((lowpass * 0.8 + thump * 0.5) * env * volume);
    }

    wav(&samples)
}
