#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EnvironmentProfile {
    pub wet_mix: f32,
    pub reflection: f32,
    pub absorption: f32,
}

impl EnvironmentProfile {
    pub fn validate(self) -> Result<Self, &'static str> {
        for v in [self.wet_mix, self.reflection, self.absorption] {
            if !v.is_finite() || !(0.0..=1.0).contains(&v) {
                return Err("environment values must be finite and within 0..=1");
            }
        }
        Ok(self)
    }

    pub fn interpolate(self, target: Self, amount: f32) -> Result<Self, &'static str> {
        self.validate()?;
        target.validate()?;
        if !amount.is_finite() || !(0.0..=1.0).contains(&amount) {
            return Err("interpolation amount must be within 0..=1");
        }
        let lerp = |a: f32, b: f32| a + (b - a) * amount;
        Ok(Self {
            wet_mix: lerp(self.wet_mix, target.wet_mix),
            reflection: lerp(self.reflection, target.reflection),
            absorption: lerp(self.absorption, target.absorption),
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReverbBlend {
    pub air: EnvironmentProfile,
    pub water: EnvironmentProfile,
    pub transition_seconds: f32,
}

impl ReverbBlend {
    pub fn validate(self) -> Result<Self, &'static str> {
        self.air.validate()?;
        self.water.validate()?;
        if !self.transition_seconds.is_finite()
            || !(0.05..=3.0).contains(&self.transition_seconds)
        {
            return Err("transition must be within 0.05..=3.0 seconds");
        }
        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interpolates_environment() {
        let a = EnvironmentProfile {
            wet_mix: 0.0,
            reflection: 0.2,
            absorption: 0.4,
        };
        let b = EnvironmentProfile {
            wet_mix: 1.0,
            reflection: 0.8,
            absorption: 0.6,
        };
        assert_eq!(
            a.interpolate(b, 0.5).unwrap(),
            EnvironmentProfile {
                wet_mix: 0.5,
                reflection: 0.5,
                absorption: 0.5
            }
        );
    }

    #[test]
    fn rejects_bad_transition() {
        let p = EnvironmentProfile {
            wet_mix: 0.2,
            reflection: 0.3,
            absorption: 0.4,
        };
        assert!(
            ReverbBlend {
                air: p,
                water: p,
                transition_seconds: 0.01
            }
            .validate()
            .is_err()
        );
    }
}
