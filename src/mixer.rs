//! Pure sound-mixing policy: decides what to do with one starting sound.
//!
//! No Horizon types appear here, so it is testable without the SDK. The native adapter in `lib.rs`
//! feeds it the identifier, source index, volume and pitch of a sound and applies the decision.

/// Number of sound categories, in vanilla `SoundSource` order
/// (master, music, records, weather, blocks, hostile, neutral, players, ambient, voice, ui).
pub const SOURCE_COUNT: usize = 11;

/// Highest volume the mixer will ask for, so a boosted sound cannot clip.
pub const MAX_VOLUME: f32 = 2.0;
/// Pitch range the mixer will ask for.
pub const PITCH_RANGE: (f32, f32) = (0.5, 2.0);

/// What the adapter should do with a starting sound.
#[derive(Clone, Debug, PartialEq)]
pub enum Decision {
    /// Leave the sound as the game asked for it.
    Keep,
    /// Play nothing.
    Drop,
    /// Play with these values instead.
    Edit {
        identifier: Option<String>,
        volume: f32,
        pitch: f32,
    },
}

/// A fragment-matched multiplier: applies to identifiers that contain `fragment`.
#[derive(Clone, Debug, PartialEq)]
pub struct Factor {
    pub fragment: String,
    pub factor: f32,
}

/// Replaces events whose identifier equals `from` with `to`.
#[derive(Clone, Debug, PartialEq)]
pub struct Replacement {
    pub from: String,
    pub to: String,
}

/// The mixer's rules. `Default` changes nothing.
#[derive(Clone, Debug, PartialEq)]
pub struct MixerRules {
    pub source_gain: [f32; SOURCE_COUNT],
    pub muted: Vec<String>,
    pub loudness: Vec<Factor>,
    pub pitch: Vec<Factor>,
    pub replacements: Vec<Replacement>,
}

impl Default for MixerRules {
    fn default() -> Self {
        Self {
            source_gain: [1.0; SOURCE_COUNT],
            muted: Vec::new(),
            loudness: Vec::new(),
            pitch: Vec::new(),
            replacements: Vec::new(),
        }
    }
}

impl MixerRules {
    /// Rejects non-finite or negative gains and empty fragments, so a bad config cannot silence or corrupt audio.
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.source_gain.iter().any(|g| !g.is_finite() || *g < 0.0) {
            return Err("source gains must be finite and not negative");
        }
        let factors = self.loudness.iter().chain(self.pitch.iter());
        for f in factors {
            if f.fragment.is_empty() || !f.factor.is_finite() || f.factor <= 0.0 {
                return Err("factors need a non-empty fragment and a finite positive value");
            }
        }
        if self.muted.iter().any(String::is_empty) {
            return Err("muted fragments must not be empty");
        }
        if self
            .replacements
            .iter()
            .any(|r| r.from.is_empty() || r.to.is_empty())
        {
            return Err("replacements need non-empty identifiers");
        }
        Ok(())
    }

    /// Decides what to do with a sound about to start.
    ///
    /// `source` is the sound's category index; an unknown index counts as unity gain.
    pub fn decide(&self, identifier: &str, source: usize, volume: f32, pitch: f32) -> Decision {
        if self.muted.iter().any(|m| identifier.contains(m.as_str())) {
            return Decision::Drop;
        }
        let gain = self.source_gain.get(source).copied().unwrap_or(1.0);
        let loud = product(&self.loudness, identifier);
        let shift = product(&self.pitch, identifier);
        let replaced = self
            .replacements
            .iter()
            .find(|r| r.from == identifier)
            .map(|r| r.to.clone());

        let new_volume = (volume * gain * loud).clamp(0.0, MAX_VOLUME);
        let new_pitch = (pitch * shift).clamp(PITCH_RANGE.0, PITCH_RANGE.1);
        if !new_volume.is_finite() || !new_pitch.is_finite() {
            return Decision::Keep;
        }
        let unchanged = replaced.is_none()
            && (new_volume - volume).abs() < f32::EPSILON
            && (new_pitch - pitch).abs() < f32::EPSILON;
        if unchanged {
            return Decision::Keep;
        }
        Decision::Edit {
            identifier: replaced,
            volume: new_volume,
            pitch: new_pitch,
        }
    }
}

fn product(factors: &[Factor], identifier: &str) -> f32 {
    factors
        .iter()
        .filter(|f| identifier.contains(f.fragment.as_str()))
        .map(|f| f.factor)
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn factor(fragment: &str, factor: f32) -> Factor {
        Factor {
            fragment: fragment.into(),
            factor,
        }
    }

    #[test]
    fn default_rules_keep_every_sound() {
        let rules = MixerRules::default();
        assert_eq!(
            rules.decide("minecraft:block.stone.step", 4, 0.8, 1.0),
            Decision::Keep
        );
    }

    #[test]
    fn muted_fragment_drops_only_matching_sounds() {
        let rules = MixerRules {
            muted: vec!["block.grass.step".into()],
            ..MixerRules::default()
        };
        assert_eq!(
            rules.decide("minecraft:block.grass.step", 4, 1.0, 1.0),
            Decision::Drop
        );
        assert_eq!(
            rules.decide("minecraft:block.stone.step", 4, 1.0, 1.0),
            Decision::Keep
        );
    }

    #[test]
    fn source_gain_and_loudness_multiply() {
        let mut rules = MixerRules {
            loudness: vec![factor("attack", 1.5)],
            ..MixerRules::default()
        };
        rules.source_gain[7] = 0.5;
        // 0.8 * 0.5 * 1.5 = 0.6
        match rules.decide("minecraft:entity.player.attack.strong", 7, 0.8, 1.0) {
            Decision::Edit {
                volume,
                pitch,
                identifier,
            } => {
                assert!((volume - 0.6).abs() < 1e-6);
                assert!((pitch - 1.0).abs() < 1e-6);
                assert_eq!(identifier, None);
            }
            other => panic!("expected an edit, got {other:?}"),
        }
    }

    #[test]
    fn volume_and_pitch_are_clamped() {
        let rules = MixerRules {
            loudness: vec![factor("boom", 10.0)],
            pitch: vec![factor("boom", 10.0)],
            ..MixerRules::default()
        };
        match rules.decide("x:boom", 0, 1.0, 1.0) {
            Decision::Edit { volume, pitch, .. } => {
                assert_eq!(volume, MAX_VOLUME);
                assert_eq!(pitch, PITCH_RANGE.1);
            }
            other => panic!("expected an edit, got {other:?}"),
        }
    }

    #[test]
    fn replacement_changes_identifier_even_when_levels_match() {
        let rules = MixerRules {
            replacements: vec![Replacement {
                from: "minecraft:ui.button.click".into(),
                to: "mymod:click".into(),
            }],
            ..MixerRules::default()
        };
        match rules.decide("minecraft:ui.button.click", 10, 1.0, 1.0) {
            Decision::Edit { identifier, .. } => {
                assert_eq!(identifier.as_deref(), Some("mymod:click"))
            }
            other => panic!("expected an edit, got {other:?}"),
        }
        // Only an exact identifier match is replaced.
        assert_eq!(
            rules.decide("minecraft:ui.button.click2", 10, 1.0, 1.0),
            Decision::Keep
        );
    }

    #[test]
    fn decisions_are_stable_when_recomputed_from_the_unedited_baseline() {
        let mut rules = MixerRules::default();
        rules.source_gain[4] = 0.5;
        rules.pitch.push(factor("step", 1.25));

        let first = rules.decide("minecraft:block.stone.step", 4, 1.0, 1.0);
        let next_refresh = rules.decide("minecraft:block.stone.step", 4, 1.0, 1.0);

        assert_eq!(first, next_refresh);
        assert_eq!(
            first,
            Decision::Edit {
                identifier: None,
                volume: 0.5,
                pitch: 1.25,
            }
        );
    }

    #[test]
    fn unknown_source_index_is_unity_gain() {
        let rules = MixerRules::default();
        assert_eq!(rules.decide("a:b", 99, 1.0, 1.0), Decision::Keep);
    }

    #[test]
    fn non_finite_input_is_left_alone() {
        let rules = MixerRules::default();
        assert_eq!(rules.decide("a:b", 0, f32::NAN, 1.0), Decision::Keep);
    }

    #[test]
    fn validate_rejects_bad_config() {
        let mut rules = MixerRules::default();
        assert!(rules.validate().is_ok());
        rules.source_gain[3] = -1.0;
        assert!(rules.validate().is_err());
        let rules = MixerRules {
            pitch: vec![factor("", 1.0)],
            ..MixerRules::default()
        };
        assert!(rules.validate().is_err());
        let rules = MixerRules {
            loudness: vec![factor("a", f32::INFINITY)],
            ..MixerRules::default()
        };
        assert!(rules.validate().is_err());
    }
}
