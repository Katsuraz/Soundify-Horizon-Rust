use std::fmt;

/// Logical sound identifier; it is not a path to a bundled asset.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct SoundId(pub String);

impl SoundId {
    pub fn new(value: impl Into<String>) -> Result<Self, &'static str> {
        let value = value.into();
        if value.trim().is_empty() || value.contains('\\') || value.starts_with('/') {
            return Err("sound id must be a non-empty logical identifier");
        }
        Ok(Self(value))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PitchPolicy {
    Fixed(f32),
    Range { min: f32, max: f32 },
}

impl PitchPolicy {
    pub fn validate(self) -> Result<Self, &'static str> {
        match self {
            Self::Fixed(v) if v.is_finite() && v > 0.0 => Ok(self),
            Self::Range { min, max }
                if min.is_finite() && max.is_finite() && min > 0.0 && max >= min =>
            {
                Ok(self)
            }
            _ => Err("pitch must be finite, positive, and have max >= min"),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PlaybackRequest {
    pub sound: SoundId,
    pub volume: f32,
    pub pitch: PitchPolicy,
    pub position: Option<[f64; 3]>,
    pub delay_ticks: u32,
}

impl PlaybackRequest {
    pub fn validate(&self) -> Result<(), &'static str> {
        if !self.volume.is_finite() || !(0.0..=4.0).contains(&self.volume) {
            return Err("volume must be finite and within 0..=4");
        }
        self.pitch.validate()?;
        if let Some(position) = self.position {
            if !position.iter().all(|v| v.is_finite()) {
                return Err("position coordinates must be finite");
            }
        }
        Ok(())
    }
}

impl fmt::Display for SoundId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_request() {
        let r = PlaybackRequest {
            sound: SoundId::new("minecraft:block.grass.step").unwrap(),
            volume: 0.8,
            pitch: PitchPolicy::Range { min: 0.9, max: 1.1 },
            position: Some([1.0, 64.0, -3.0]),
            delay_ticks: 0,
        };
        assert!(r.validate().is_ok());
    }

    #[test]
    fn rejects_invalid_gain_and_pitch() {
        let r = PlaybackRequest {
            sound: SoundId::new("test:sound").unwrap(),
            volume: f32::NAN,
            pitch: PitchPolicy::Fixed(0.0),
            position: None,
            delay_ticks: 0,
        };
        assert!(r.validate().is_err());
    }
}
