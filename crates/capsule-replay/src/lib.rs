#![forbid(unsafe_code)]
use capsule_contract::Capsule;
use capsule_fingerprint::hex;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReceiptAggregate {
    pub payload_digest: String,
    pub receipt: String,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReceiptEvent {
    ReceiptIssued,
    ReplayRejected,
}
pub trait ReceiptPort {
    fn validate(&self, capsule: &Capsule) -> bool;
}
pub struct LocalReceiptVerifier;
impl ReceiptPort for LocalReceiptVerifier {
    fn validate(&self, capsule: &Capsule) -> bool {
        verify(capsule)
    }
}

pub fn payload_digest(capsule: &Capsule) -> String {
    let canonical = serde_json::to_string(&(
        &capsule.schema_version,
        &capsule.sanitized_text,
        &capsule.entities,
        &capsule.braid,
        &capsule.quality,
        &capsule.warnings,
        &capsule.source_format,
        &capsule.export_eligibility,
    ))
    .expect("public payload is serializable");
    hex(canonical)
}

pub fn receipt(manifest: &str, payload_digest: &str) -> String {
    hex(format!("SC2\0{}\0{}", hex(manifest), payload_digest))
}

pub fn verify(capsule: &Capsule) -> bool {
    capsule.schema_version == "support-capsule/v1"
        && !capsule.payload_digest.is_empty()
        && payload_digest(capsule) == capsule.payload_digest
        && receipt(&capsule.manifest, &capsule.payload_digest) == capsule.receipt
        && capsule_artifact::verify_manifest(&capsule.manifest, &capsule.payload_digest)
}

#[cfg(test)]
mod tests {
    use super::*;
    use capsule_contract::{ExportEligibility, Quality};
    fn sample() -> Capsule {
        Capsule {
            schema_version: "support-capsule/v1".into(),
            sanitized_text: "safe".into(),
            entities: vec![],
            braid: vec![],
            payload_digest: String::new(),
            receipt: String::new(),
            manifest: String::new(),
            transfer_frames: vec![],
            quality: Quality {
                detected: 0,
                replaced: 0,
                retained_fields: 0,
                structure_retention_ratio: 1.0,
                abstained: false,
            },
            warnings: vec![],
            source_format: "plain".into(),
            export_eligibility: ExportEligibility::Ready,
        }
    }
    #[test]
    fn replay_rejects_changed_public_payload() {
        let mut c = sample();
        c.payload_digest = payload_digest(&c);
        c.manifest = format!(
            "{{\"schema\":\"support-capsule/v1\",\"product\":\"Support Capsule\",\"root\":\"c\",\"payload_digest\":\"{}\",\"nodes\":[{{\"id\":\"a\",\"parent\":null,\"kind\":\"source\"}},{{\"id\":\"b\",\"parent\":\"a\",\"kind\":\"sanitized\"}},{{\"id\":\"c\",\"parent\":\"b\",\"kind\":\"private-vault\"}}]}}",
            c.payload_digest
        );
        c.receipt = receipt(&c.manifest, &c.payload_digest);
        assert!(verify(&c));
        c.sanitized_text.push('!');
        assert!(!verify(&c));
    }

    #[test]
    fn future_schema_rejects_even_with_recomputed_integrity() {
        let mut c = sample();
        c.schema_version = "support-capsule/v99".into();
        c.payload_digest = payload_digest(&c);
        c.manifest = format!(
            "{{\"schema\":\"support-capsule/v1\",\"product\":\"Support Capsule\",\"root\":\"c\",\"payload_digest\":\"{}\",\"nodes\":[{{\"id\":\"a\",\"parent\":null,\"kind\":\"source\"}},{{\"id\":\"b\",\"parent\":\"a\",\"kind\":\"sanitized\"}},{{\"id\":\"c\",\"parent\":\"b\",\"kind\":\"private-vault\"}}]}}",
            c.payload_digest
        );
        c.receipt = receipt(&c.manifest, &c.payload_digest);
        assert!(!verify(&c));
    }
}
