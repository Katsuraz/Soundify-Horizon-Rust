#![deny(unsafe_code)]

//! Soundify-inspired Horizon native mod.
//!
//! The debug build plays one short generated PCM tone on the first client tick.
//! This smoke test verifies the pinned SDK's local PCM playback path without
//! bundling or copying any source-mod audio assets.

use mod_api::{ClientHost, ClientTickPostEvent, Hooks, LoopContext, SoundPlay};
use soundify_horizon_core::{Decision, MixerRules};
use std::sync::OnceLock;

pub use soundify_horizon_core as core;

/// The active mixer rules. Defaults change nothing; config loading will replace this later.
fn rules() -> &'static MixerRules {
    static RULES: OnceLock<MixerRules> = OnceLock::new();
    RULES.get_or_init(MixerRules::default)
}

#[derive(Default)]
struct Soundify;

#[mod_api::horizon_mod]
impl Hooks for Soundify {
    /// `PlaySoundEvent`: runs for every sound the client starts, before the engine's own checks.
    /// Declared at `crates/horizon-mod-vocab/src/hooks/sound_events.rs` (pinned commit `7ec3f5b`); the
    /// loop-context parameter order follows the game's own loop-hook tests and the flat target
    /// `horizon_client_render::sound_engine::hooks::native_play_sound`. Answer fast: this is on the sound path.
    fn play_sound(
        &self,
        _context: &dyn LoopContext,
        _instance: u64,
        _starting: bool,
        _original: &SoundPlay,
        sound: &mut Option<SoundPlay>,
    ) {
        let Some(play) = sound.as_mut() else {
            return;
        };
        match rules().decide(
            &play.identifier,
            play.source.index(),
            play.volume,
            play.pitch,
        ) {
            Decision::Keep => {}
            Decision::Drop => *sound = None,
            Decision::Edit {
                identifier,
                volume,
                pitch,
            } => {
                if let Some(identifier) = identifier {
                    play.identifier = identifier;
                }
                play.volume = volume;
                play.pitch = pitch;
            }
        }
    }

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
