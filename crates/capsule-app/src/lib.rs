#![forbid(unsafe_code)]
use capsule_braid::RashTimelinePort;
use capsule_classify::EntityRegistryPort;
use capsule_contract::{Capsule, ExportEligibility};
use capsule_detect::SdsDetectorPort;
use capsule_ecs::EcsPort;
use capsule_format::FormatProbePort;
use capsule_ingest::TextInputPort;
use capsule_policy::PolicyPort;
use capsule_replay::ReceiptPort;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error(transparent)]
    Ingest(#[from] capsule_ingest::IngestError),
    #[error(transparent)]
    Format(#[from] capsule_format::FormatError),
    #[error("deterministic replay failed")]
    Replay,
}
pub fn process(input: &str, salt: &str) -> Result<Capsule, AppError> {
    let accepted = capsule_ingest::LocalIntake.admit(input)?;
    let batch = capsule_format::LocalFormatProbe.classify(accepted.text)?;
    let source_format = batch.format;
    let mut events = batch.events;
    if !capsule_timeline::monotonic(&events) {
        return Err(AppError::Replay);
    }
    let retained_fields = capsule_ecs::LocalEcs
        .normalize_batch(&mut events)
        .retained_fields;
    let findings = capsule_detect::LocalSdsDetector.detect(&events).findings;
    let clusters = capsule_classify::LocalEntityRegistry
        .register(&findings)
        .clusters;
    let policy = capsule_policy::LocalPolicy.plan(&findings);
    let entities = capsule_pseudonym::pseudonymize(&clusters, salt);
    let (sanitized_text, replaced) =
        capsule_transform::apply(&events, &findings, &clusters, &entities);
    let braid = capsule_braid::LocalRashTimeline.project(&entities).nodes;
    let vault_digest = capsule_vault::private_digest(&clusters, &entities);
    let source_digest = capsule_fingerprint::hex(input);
    let output_digest = capsule_fingerprint::hex(&sanitized_text);
    let nodes = capsule_qudag::chain(&[
        ("source", &source_digest),
        ("sanitized", &output_digest),
        ("private-vault", &vault_digest),
    ]);
    let abstained = policy
        .decisions
        .iter()
        .any(|decision| *decision == capsule_policy::Decision::Abstain);
    let export_eligibility = if findings.is_empty() {
        ExportEligibility::ReviewRequired
    } else if abstained || replaced != findings.len() {
        ExportEligibility::Blocked
    } else {
        ExportEligibility::Ready
    };
    let quality = capsule_quality::measure(
        findings.len(),
        replaced,
        retained_fields,
        events.len(),
        sanitized_text.lines().count(),
        abstained,
    );
    let warnings = if findings.is_empty() {
        vec!["No supported sensitive pattern was detected; review manually before sharing.".into()]
    } else {
        vec!["Rule-based browser rehearsal: it can miss names, uncommon identifiers, and context-dependent PII.".into()]
    };
    let mut capsule = Capsule {
        schema_version: "support-capsule/v1".into(),
        sanitized_text,
        entities,
        braid,
        payload_digest: String::new(),
        receipt: String::new(),
        manifest: String::new(),
        transfer_frames: Vec::new(),
        quality,
        warnings,
        source_format,
        export_eligibility,
    };
    capsule.payload_digest = capsule_replay::payload_digest(&capsule);
    capsule.manifest = capsule_artifact::manifest(&nodes, &capsule.payload_digest);
    capsule.receipt = capsule_replay::receipt(&capsule.manifest, &capsule.payload_digest);
    capsule.transfer_frames = capsule_qr::frames(&format!(
        "{}\nreceipt={}",
        capsule.manifest, capsule.receipt
    ));
    if !verify_capsule(&capsule) {
        return Err(AppError::Replay);
    }
    let _bounded_claims = capsule_evidence::assertions(&capsule);
    Ok(capsule)
}

pub fn verify_capsule(capsule: &Capsule) -> bool {
    if !capsule_replay::LocalReceiptVerifier.validate(capsule) {
        return false;
    }
    let expected = format!("{}\nreceipt={}", capsule.manifest, capsule.receipt);
    capsule_qr::reassemble(&capsule.transfer_frames).is_ok_and(|payload| payload == expected)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn full_pipeline_is_deterministic_and_private() {
        let input="ts=2026-12-17T10:00:00Z level=error user=nick@example.com ip=10.1.2.3\nts=2026-12-17T10:00:01Z level=info user=nick@example.com status=recovered";
        let a = process(input, "demo").unwrap();
        let b = process(input, "demo").unwrap();
        assert_eq!(a.receipt, b.receipt);
        assert!(!a.sanitized_text.contains("nick@example.com"));
        let exported = capsule_export::json(&a).unwrap();
        assert!(!exported.contains("nick@example.com"));
        assert!(!exported.contains("10.1.2.3"));
        assert_eq!(a.entities.len(), 2);
        assert!(verify_capsule(&a));
    }
    #[test]
    fn rejected_input_does_not_create_capsule() {
        assert!(process("{broken", "demo").is_err());
    }
    #[test]
    fn no_findings_require_review_and_cannot_look_ready() {
        let capsule = process("level=info status=ok", "demo").unwrap();
        assert_eq!(
            capsule.export_eligibility,
            ExportEligibility::ReviewRequired
        );
    }
}
