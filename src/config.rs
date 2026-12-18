//! JSON config decoding for user-editable mixer rules.
use crate::mixer::{Factor, MixerRules, Replacement, SOURCE_COUNT};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};

const MAX_RULES_PER_KIND: usize = 256;
const MAX_MATCH_BYTES: usize = 256;

const SOURCES: [&str; SOURCE_COUNT] = [
    "master", "music", "records", "weather", "blocks", "hostile", "neutral", "players", "ambient",
    "voice", "ui",
];

const MAX_PROFILES: usize = 16;
const MAX_PROFILE_NAME_BYTES: usize = 32;

/// A validated collection of named sound setups.
#[derive(Clone, Debug, PartialEq)]
pub struct ProfileConfig {
    pub active_profile: String,
    pub profiles: BTreeMap<String, MixerRules>,
}

impl ProfileConfig {
    /// Returns the selected profile. Parsing guarantees that it exists.
    pub fn active_rules(&self) -> Option<&MixerRules> {
        self.profiles.get(&self.active_profile)
    }
}

/// Parse either the original single-profile document or the named-profile format.
///
/// Keeping the original format readable avoids breaking existing user configs.
pub fn parse_profile_config(input: &str) -> Result<ProfileConfig, &'static str> {
    let root: Value = serde_json::from_str(input).map_err(|_| "config must be valid JSON")?;
    let object = root.as_object().ok_or("config root must be an object")?;

    if !object.contains_key("profiles") {
        return Ok(ProfileConfig {
            active_profile: "default".into(),
            profiles: BTreeMap::from([("default".into(), parse_rules(input)?)]),
        });
    }

    reject_unknown(object, &["active_profile", "profiles"])?;
    let active_profile = object
        .get("active_profile")
        .and_then(Value::as_str)
        .ok_or("active_profile must be a profile name")?;
    validate_profile_name(active_profile)?;

    let entries = object
        .get("profiles")
        .and_then(Value::as_object)
        .ok_or("profiles must be an object")?;
    if entries.is_empty() || entries.len() > MAX_PROFILES {
        return Err("profiles must contain between 1 and 16 profiles");
    }

    let mut profiles = BTreeMap::new();
    for (name, value) in entries {
        validate_profile_name(name)?;
        let encoded = serde_json::to_string(value).map_err(|_| "profile could not be encoded")?;
        profiles.insert(name.clone(), parse_rules(&encoded)?);
    }

    if !profiles.contains_key(active_profile) {
        return Err("active_profile does not exist");
    }

    Ok(ProfileConfig {
        active_profile: active_profile.into(),
        profiles,
    })
}

fn validate_profile_name(name: &str) -> Result<(), &'static str> {
    if name.is_empty()
        || name.len() > MAX_PROFILE_NAME_BYTES
        || !name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
    {
        return Err("profile names must be 1-32 ASCII letters, numbers, '_' or '-'");
    }
    Ok(())
}

/// Parse a Soundify mixer JSON document and validate every rule before use.
///
/// Unknown keys and malformed values are rejected so typos never silently change behavior.
pub fn parse_rules(input: &str) -> Result<MixerRules, &'static str> {
    let root: Value = serde_json::from_str(input).map_err(|_| "config must be valid JSON")?;
    let object = root.as_object().ok_or("config root must be an object")?;
    reject_unknown(
        object,
        &["source_gain", "muted", "loudness", "pitch", "replacements"],
    )?;

    let mut rules = MixerRules::default();
    if let Some(value) = object.get("source_gain") {
        let gains = value.as_object().ok_or("source_gain must be an object")?;
        for (name, value) in gains {
            let index = SOURCES
                .iter()
                .position(|source| *source == name)
                .ok_or("source_gain contains an unknown sound category")?;
            let gain = value.as_f64().ok_or("source gains must be numbers")? as f32;
            if !gain.is_finite() || gain < 0.0 {
                return Err("source gains must be finite and not negative");
            }
            rules.source_gain[index] = gain;
        }
    }

    if let Some(value) = object.get("muted") {
        let entries = value.as_array().ok_or("muted must be an array")?;
        if entries.len() > MAX_RULES_PER_KIND {
            return Err("too many muted fragments");
        }
        rules.muted = entries
            .iter()
            .map(|entry| {
                entry
                    .as_str()
                    .map(str::to_owned)
                    .ok_or("muted entries must be strings")
            })
            .collect::<Result<_, _>>()?;
        if rules
            .muted
            .iter()
            .any(|fragment| fragment.len() > MAX_MATCH_BYTES)
        {
            return Err("muted fragments are too long");
        }
    }

    if let Some(value) = object.get("loudness") {
        rules.loudness = parse_factors(value, "loudness")?;
    }
    if let Some(value) = object.get("pitch") {
        rules.pitch = parse_factors(value, "pitch")?;
    }

    if let Some(value) = object.get("replacements") {
        let entries = value.as_array().ok_or("replacements must be an array")?;
        if entries.len() > MAX_RULES_PER_KIND {
            return Err("too many replacements");
        }
        let mut replacement_sources = BTreeSet::new();
        for entry in entries {
            let fields = entry
                .as_object()
                .ok_or("each replacement must be an object")?;
            reject_unknown(fields, &["from", "to"])?;
            let from = fields
                .get("from")
                .and_then(Value::as_str)
                .ok_or("each replacement needs a string from")?;
            let to = fields
                .get("to")
                .and_then(Value::as_str)
                .ok_or("each replacement needs a string to")?;
            if from.len() > MAX_MATCH_BYTES || to.len() > MAX_MATCH_BYTES {
                return Err("replacement identifiers are too long");
            }
            if from.is_empty() || to.is_empty() {
                return Err("replacement identifiers must not be empty");
            }
            if !replacement_sources.insert(from) {
                return Err("replacement source identifiers must be unique");
            }
            rules.replacements.push(Replacement {
                from: from.into(),
                to: to.into(),
            });
        }
    }

    rules.validate()?;
    Ok(rules)
}

fn parse_factors(value: &Value, name: &str) -> Result<Vec<Factor>, &'static str> {
    let entries = value.as_array().ok_or(match name {
        "pitch" => "pitch must be an array",
        _ => "loudness must be an array",
    })?;
    if entries.len() > MAX_RULES_PER_KIND {
        return Err("too many sound factors");
    }

    entries
        .iter()
        .map(|entry| {
            let fields = entry.as_object().ok_or("each factor must be an object")?;
            reject_unknown(fields, &["fragment", "factor"])?;
            let fragment = fields
                .get("fragment")
                .and_then(Value::as_str)
                .ok_or("each factor needs a string fragment")?;
            if fragment.len() > MAX_MATCH_BYTES {
                return Err("sound match fragments are too long");
            }
            let factor = fields
                .get("factor")
                .and_then(Value::as_f64)
                .ok_or("each factor needs a numeric factor")? as f32;
            if !factor.is_finite() || factor <= 0.0 {
                return Err("factors must be finite and positive");
            }
            Ok(Factor {
                fragment: fragment.into(),
                factor,
            })
        })
        .collect()
}

fn reject_unknown(object: &Map<String, Value>, allowed: &[&str]) -> Result<(), &'static str> {
    if object.keys().any(|key| !allowed.contains(&key.as_str())) {
        Err("config contains an unknown key")
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_all_supported_rule_types() {
        let rules = parse_rules(
            r#"{
                "source_gain": {"blocks": 0.5, "ui": 0.8},
                "muted": ["minecraft:entity.bat.ambient"],
                "loudness": [{"fragment": "entity.player.attack", "factor": 1.25}],
                "pitch": [{"fragment": "block.note_block", "factor": 0.9}],
                "replacements": [{"from": "minecraft:ui.button.click", "to": "soundify:click"}]
            }"#,
        )
        .unwrap();
        assert_eq!(rules.source_gain[4], 0.5);
        assert_eq!(rules.source_gain[10], 0.8);
        assert_eq!(rules.muted, ["minecraft:entity.bat.ambient"]);
        assert_eq!(rules.loudness[0].factor, 1.25);
        assert_eq!(rules.pitch[0].factor, 0.9);
        assert_eq!(rules.replacements[0].to, "soundify:click");
    }

    #[test]
    fn missing_fields_keep_safe_defaults() {
        let rules = parse_rules("{}").unwrap();
        assert_eq!(rules, MixerRules::default());
    }

    #[test]
    fn parses_and_selects_named_profiles() {
        let config = parse_profile_config(
            r#"{
                "active_profile": "cinematic",
                "profiles": {
                    "cinematic": {"source_gain": {"music": 0.8}},
                    "minimal": {"muted": ["minecraft:entity.bat.ambient"]}
                }
            }"#,
        )
        .unwrap();
        assert_eq!(config.active_profile, "cinematic");
        assert_eq!(config.profiles.len(), 2);
        assert_eq!(config.active_rules().unwrap().source_gain[1], 0.8);
        assert!(config.active_rules().unwrap().muted.is_empty());
    }

    #[test]
    fn legacy_config_becomes_default_profile() {
        let config = parse_profile_config(r#"{"source_gain":{"blocks":0.6}}"#).unwrap();
        assert_eq!(config.active_profile, "default");
        assert_eq!(config.active_rules().unwrap().source_gain[4], 0.6);
    }

    #[test]
    fn rejects_invalid_profile_selection_and_names() {
        for input in [
            r#"{"active_profile":"missing","profiles":{"default":{}}}"#,
            r#"{"active_profile":"bad name","profiles":{"bad name":{}}}"#,
            r#"{"active_profile":"default","profiles":{}}"#,
            r#"{"active_profile":"default","profiles":{"default":{"unknown":1}}}"#,
            r#"{"active_profile":"default","profiles":{"default":{},"a":{},"b":{},"c":{},"d":{},"e":{},"f":{},"g":{},"h":{},"i":{},"j":{},"k":{},"l":{},"m":{},"n":{},"o":{},"p":{}}}"#,
        ] {
            assert!(parse_profile_config(input).is_err(), "accepted {input}");
        }
    }

    #[test]
    fn rejects_unknown_categories_keys_and_invalid_values() {
        let too_long = format!(r#"{{"muted":["{}"]}}"#, "x".repeat(MAX_MATCH_BYTES + 1));
        for input in [
            r#"{"source_gain":{"unknown":0.5}}"#,
            r#"{"source_gain":{"blocks":-1}}"#,
            r#"{"muted":[1]}"#,
            r#"{"loudness":[{"fragment":"x","factor":0}]}"#,
            r#"{"pitch":[{"fragment":"","factor":1}]}"#,
            r#"{"replacements":[{"from":"x"}]}"#,
            r#"{"replacements":[{"from":"x","to":"a:b"},{"from":"x","to":"c:d"}]}"#,
            r#"{"replacements":[{"from":"","to":"a:b"}]}"#,
            too_long.as_str(),
            r#"{"typo":true}"#,
            r#"[]"#,
            "not json",
        ] {
            assert!(parse_rules(input).is_err(), "accepted {input}");
        }
    }
}
