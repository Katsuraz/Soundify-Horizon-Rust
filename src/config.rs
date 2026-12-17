//! JSON config decoding for user-editable mixer rules.
use crate::mixer::{Factor, MixerRules, Replacement, SOURCE_COUNT};
use serde_json::{Map, Value};

const MAX_RULES_PER_KIND: usize = 256;
const MAX_MATCH_BYTES: usize = 256;

const SOURCES: [&str; SOURCE_COUNT] = [
    "master", "music", "records", "weather", "blocks", "hostile", "neutral", "players", "ambient",
    "voice", "ui",
];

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
        if rules.muted.iter().any(|fragment| fragment.len() > MAX_MATCH_BYTES) {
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
    fn rejects_unknown_categories_keys_and_invalid_values() {
        for input in [
            r#"{"source_gain":{"unknown":0.5}}"#,
            r#"{"source_gain":{"blocks":-1}}"#,
            r#"{"muted":[1]}"#,
            r#"{"loudness":[{"fragment":"x","factor":0}]}"#,
            r#"{"pitch":[{"fragment":"","factor":1}]}"#,
            r#"{"replacements":[{"from":"x"}]}"#,
            r#"{"muted":["abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyz"]}"#,
            r#"{"typo":true}"#,
            r#"[]"#,
            "not json",
        ] {
            assert!(parse_rules(input).is_err(), "accepted {input}");
        }
    }
}
