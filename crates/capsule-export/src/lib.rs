#![forbid(unsafe_code)]
use capsule_contract::{Capsule, ExportEligibility};
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportAggregate {
    pub serialized: String,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportEvent {
    CapsuleExported,
    ExportBlocked,
}
pub trait ExportPort {
    fn serialize(&self, capsule: &Capsule) -> Result<ExportAggregate, serde_json::Error>;
}
pub struct LocalExport;
impl ExportPort for LocalExport {
    fn serialize(&self, capsule: &Capsule) -> Result<ExportAggregate, serde_json::Error> {
        json(capsule).map(|serialized| ExportAggregate { serialized })
    }
}
pub fn json(capsule: &Capsule) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(capsule)
}
pub fn authorized_json(capsule: &Capsule) -> Option<String> {
    (capsule.export_eligibility == ExportEligibility::Ready)
        .then(|| json(capsule).ok())
        .flatten()
}
pub fn contains_raw(capsule: &Capsule, needles: &[String]) -> bool {
    let serialized = json(capsule).unwrap_or_default();
    needles
        .iter()
        .any(|n| !n.is_empty() && serialized.contains(n))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn empty_needle_is_ignored() {
        let c = Capsule {
            schema_version: "support-capsule/v1".into(),
            sanitized_text: "ok".into(),
            entities: vec![],
            braid: vec![],
            payload_digest: "d".into(),
            receipt: "r".into(),
            manifest: "{}".into(),
            transfer_frames: vec![],
            quality: capsule_contract::Quality {
                detected: 0,
                replaced: 0,
                retained_fields: 0,
                structure_retention_ratio: 1.0,
                abstained: false,
            },
            warnings: vec![],
            source_format: "plain".into(),
            export_eligibility: capsule_contract::ExportEligibility::Ready,
        };
        assert!(!contains_raw(&c, &[String::new()]));
    }

    #[test]
    fn review_required_capsule_cannot_be_authorized_for_export() {
        let mut c = Capsule {
            schema_version: "support-capsule/v1".into(),
            sanitized_text: "ok".into(),
            entities: vec![],
            braid: vec![],
            payload_digest: "d".into(),
            receipt: "r".into(),
            manifest: "{}".into(),
            transfer_frames: vec![],
            quality: capsule_contract::Quality {
                detected: 0,
                replaced: 0,
                retained_fields: 0,
                structure_retention_ratio: 1.0,
                abstained: false,
            },
            warnings: vec![],
            source_format: "plain".into(),
            export_eligibility: ExportEligibility::ReviewRequired,
        };
        assert!(authorized_json(&c).is_none());
        c.export_eligibility = ExportEligibility::Ready;
        assert!(authorized_json(&c).is_some());
    }
}
