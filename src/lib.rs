#![deny(unsafe_code)]

//! Soundify-inspired Horizon native mod.
//!
//! The debug build plays one short generated PCM tone on the first client tick.
//! This smoke test verifies the pinned SDK's local PCM playback path without
//! bundling or copying any source-mod audio assets.

use mod_api::{
    ClientHost, ClientTickPostEvent, ConfigKind, Hooks, HostSide, LoopContext, PlaySoundEvent,
};
use soundify_horizon_core::{Decision, ProfileConfig};
use std::sync::{OnceLock, RwLock};

pub use soundify_horizon_core as core;

const MOD_ID: &str = "soundify_horizon_rust";
const CONFIG_FILE: &str = "soundify_horizon_rust/sounds.json";
const DEFAULT_CONFIG: &str = "{}";

/// The active mixer rules. A bad reload never replaces the last valid configuration.
fn rules() -> &'static RwLock<ProfileConfig> {
    static RULES: OnceLock<RwLock<ProfileConfig>> = OnceLock::new();
    RULES.get_or_init(|| {
        RwLock::new(ProfileConfig {
            active_profile: "default".into(),
            profiles: std::collections::BTreeMap::from([(
                "default".into(),
                soundify_horizon_core::MixerRules::default(),
            )]),
        })
    })
}

fn apply_config(config: &mod_api::ConfigFile) {
    if config.mod_id != MOD_ID || config.file != CONFIG_FILE {
        return;
    }
    let Ok(parsed) = soundify_horizon_core::parse_profile_config(&config.text) else {
        return;
    };
    if let Ok(mut active) = rules().write() {
        *active = parsed;
    }
}

#[derive(Default)]
struct Soundify;

#[mod_api::horizon_mod]
impl Hooks for Soundify {
    fn register_configs(
        &self,
        _host: HostSide<'_>,
        event: &mut mod_api::RegisterConfigsEvent<'_>,
    ) {
        event.configs.push(
            mod_api::Config::new(MOD_ID, ConfigKind::Client, DEFAULT_CONFIG)
                .file(CONFIG_FILE),
        );
    }

    fn config_loading(
        &self,
        _host: HostSide<'_>,
        event: &mut mod_api::ConfigLoadingEvent<'_>,
    ) {
        apply_config(&event.config);
    }

    fn config_reloading(
        &self,
        _host: HostSide<'_>,
        event: &mut mod_api::ConfigReloadingEvent<'_>,
    ) {
        apply_config(&event.config);
    }

    /// `PlaySoundEvent` (`hooks/sound_events.rs` at Nightly `7ec3f5b`): runs for starts,
    /// loop replays and live channel refreshes. On a start, `sound` is the current sound after
    /// earlier listeners' edits. On a live refresh, Horizon seeds it from the previous edited
    /// settings while `original` remains the instance's unedited baseline. Always calculate
    /// multipliers from that baseline during refreshes, or volume/pitch gains compound every tick.
    /// Only volume/pitch are consumed on a live refresh; identifier replacement is start-only.
    /// Setting `sound` to `None` cancels a start or stops a live channel. Keep this path fast.
    fn play_sound(&self, _context: &dyn LoopContext, event: &mut PlaySoundEvent<'_>) {
        // Copy the baseline values before mutating the event. Keeping a reference into
        // event.sound alive here would conflict with the mutable borrow used to apply edits.
        let (identifier, source, base_volume, base_pitch) = {
            let Some(current) = event.sound.as_ref() else {
                return;
            };
            let base = if event.starting {
                current
            } else {
                &event.original
            };
            (
                base.identifier.to_string(),
                base.source.index(),
                base.volume,
                base.pitch,
            )
        };
        let decision = match rules().read() {
            Ok(active) => match active.active_rules() {
                Some(profile) => {
                    profile.decide(&identifier, source, base_volume, base_pitch)
                }
                None => return,
            },
            Err(_) => return,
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
                    if event.starting {
                        if let Some(identifier) = identifier {
                            play.identifier = identifier;
                        }
                        play.volume = volume;
                        play.pitch = pitch;
                    } else if (volume - base_volume).abs() >= f32::EPSILON
                        || (pitch - base_pitch).abs() >= f32::EPSILON
                    {
                        // Do not overwrite another listener's live edit when our rule only
                        // requested a start-time identifier replacement.
                        play.volume = volume;
                        play.pitch = pitch;
                    }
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
