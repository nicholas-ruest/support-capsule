#![forbid(unsafe_code)]
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Field {
    pub key: String,
    pub value: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Event {
    pub ordinal: usize,
    pub timestamp: Option<String>,
    pub level: String,
    pub message: String,
    pub raw: String,
    pub fields: Vec<Field>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Finding {
    pub event: usize,
    pub start: usize,
    pub end: usize,
    pub kind: String,
    #[serde(skip_serializing)]
    pub original: String,
    pub confidence: f64,
    pub detector: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Entity {
    pub id: String,
    pub kind: String,
    pub pseudonym: String,
    pub events: Vec<usize>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct BraidNode {
    pub entity: String,
    pub event: usize,
    pub lane: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Quality {
    pub detected: usize,
    pub replaced: usize,
    pub retained_fields: usize,
    pub structure_retention_ratio: f64,
    pub abstained: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ExportEligibility {
    Ready,
    ReviewRequired,
    Blocked,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Capsule {
    pub schema_version: String,
    pub sanitized_text: String,
    pub entities: Vec<Entity>,
    pub braid: Vec<BraidNode>,
    pub payload_digest: String,
    pub receipt: String,
    pub manifest: String,
    pub transfer_frames: Vec<String>,
    pub quality: Quality,
    pub warnings: Vec<String>,
    pub source_format: String,
    pub export_eligibility: ExportEligibility,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finding_hides_original_from_json() {
        let f = Finding {
            event: 0,
            start: 0,
            end: 3,
            kind: "email".into(),
            original: "a@b".into(),
            confidence: 1.0,
            detector: "test".into(),
        };
        assert!(!serde_json::to_string(&f).unwrap().contains("a@b"));
    }
}
