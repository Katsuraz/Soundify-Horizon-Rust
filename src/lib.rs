//! Pure domain logic for the clean-room Soundify Horizon port.
//!
//! This crate deliberately contains no Horizon bindings yet. Native integration
//! must wait until the exact-build SDK surface has been verified.

pub mod playback;
pub mod reverb;

pub use playback::{PlaybackRequest, PitchPolicy, SoundId};
pub use reverb::{EnvironmentProfile, ReverbBlend};
