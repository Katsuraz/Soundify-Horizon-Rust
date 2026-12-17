//! Pure domain logic, kept independent of the Horizon SDK.

#[path = "../../config.rs"]
pub mod config;
#[path = "../../mixer.rs"]
pub mod mixer;
#[path = "../../playback.rs"]
pub mod playback;
#[path = "../../reverb.rs"]
pub mod reverb;

pub use config::{ProfileConfig, parse_profile_config, parse_rules};
pub use mixer::{Decision, Factor, MixerRules, Replacement};
pub use playback::{PitchPolicy, PlaybackRequest, SoundId};
pub use reverb::{EnvironmentProfile, ReverbBlend};
