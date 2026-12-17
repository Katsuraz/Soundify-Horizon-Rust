#![deny(unsafe_code)]

//! Soundify-inspired Horizon native mod.
//!
//! The debug build plays one short generated PCM tone on the first client tick.
//! This smoke test verifies the pinned SDK's local PCM playback path without
//! bundling or copying any source-mod audio assets.

use mod_api::{ClientHost, ClientTickPostEvent, Hooks};

pub use soundify_horizon_core as core;

#[derive(Default)]
struct Soundify;

#[mod_api::horizon_mod]
impl Hooks for Soundify {
    fn client_tick_post(
        &self,
        host: &mut dyn ClientHost,
        _event: &mut ClientTickPostEvent,
    ) {
        #[cfg(debug_assertions)]
        {
            use std::sync::atomic::{AtomicBool, Ordering};
            static PLAYED: AtomicBool = AtomicBool::new(false);
            if !PLAYED.swap(true, Ordering::Relaxed) {
                let samples = diagnostic_tone();
                let sound = mod_api::SoundPlay::ui("soundify_horizon_rust:diagnostic_tone");
                let _ = host.play_local_pcm(&sound, &samples, 48_000, 1, 0, 0);
            }
        }
    }
}

#[cfg(debug_assertions)]
fn diagnostic_tone() -> Vec<i16> {
    let sample_rate = 48_000.0_f32;
    let frequency = 440.0_f32;
    let amplitude = 0.08_f32;
    (0..4_800)
        .map(|index| {
            let time = index as f32 / sample_rate;
            let sample = (std::f32::consts::TAU * frequency * time).sin() * amplitude;
            (sample * i16::MAX as f32) as i16
        })
        .collect()
}
