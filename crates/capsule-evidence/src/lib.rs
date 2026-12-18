#![forbid(unsafe_code)]
use capsule_contract::Capsule;
pub fn assertions(c: &Capsule) -> Vec<String> {
    vec![
        format!("entities={}", c.entities.len()),
        format!("receipt={}", &c.receipt[..12.min(c.receipt.len())]),
        format!("abstained={}", c.quality.abstained),
        format!("format={}", c.source_format),
    ]
}
#[cfg(test)]
mod tests {
    use super::*;
    use capsule_contract::{ExportEligibility, Quality};
    #[test]
    fn emits_four_bounded_claims() {
        let c = Capsule {
            schema_version: "support-capsule/v1".into(),
            sanitized_text: "".into(),
            entities: vec![],
            braid: vec![],
            payload_digest: "d".into(),
            receipt: "abc".into(),
            manifest: "".into(),
            transfer_frames: vec![],
            quality: Quality {
                detected: 0,
                replaced: 0,
                retained_fields: 0,
                structure_retention_ratio: 0.0,
                abstained: true,
            },
            warnings: vec![],
            source_format: "plain".into(),
            export_eligibility: ExportEligibility::Blocked,
        };
        assert_eq!(assertions(&c).len(), 4);
    }
}
