#![deny(unsafe_code)]

//! Soundify-inspired Horizon native mod.
//!
//! The debug build plays one short generated PCM tone on the first client tick.
//! This smoke test verifies the pinned SDK's local PCM playback path without
//! bundling or copying any source-mod audio assets.

use mod_api::{ClientHost, ClientTickPostEvent, Hooks, LoopContext, PlaySoundEvent};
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
    /// `PlaySoundEvent` (`hooks/sound_events.rs` at Nightly `7ec3f5b`): runs for every sound the client
    /// starts, and again each tick for a sound that is still playing (`event.starting` tells which), so the
    /// decision must depend only on the sound itself: it then gives the same answer every time.
    /// `event.sound` starts as a copy of `event.original`; edit it, or set it to `None` to play nothing.
    /// The sound path is hot: keep this fast.
    fn play_sound(&self, _context: &dyn LoopContext, event: &mut PlaySoundEvent<'_>) {
        let decision = match event.sound.as_ref() {
            Some(play) => rules().decide(
                &play.identifier,
                play.source.index(),
                play.volume,
                play.pitch,
            ),
            None => return,
        };
        match decision {
            Decision::Keep => {}
            Decision::Drop => *event.sound = None,
            Decision::Edit {
                identifier,
                volume,
                pitch,
            } => {
                if let Some(play) = event.sound.as_mut() {
                    if let Some(identifier) = identifier {
                        play.identifier = identifier;
                    }
                    play.volume = volume;
                    play.pitch = pitch;
                }
            }
        }
    }

    #[cfg_attr(not(debug_assertions), allow(unused_variables))]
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
