#![forbid(unsafe_code)]
use capsule_contract::Finding;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Replace,
    Abstain,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransformPlan {
    pub decisions: Vec<Decision>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransformEvent {
    ReplacementAdmitted,
    ReviewRequired,
}
pub trait PolicyPort {
    fn plan(&self, findings: &[Finding]) -> TransformPlan;
}
pub struct LocalPolicy;
impl PolicyPort for LocalPolicy {
    fn plan(&self, findings: &[Finding]) -> TransformPlan {
        TransformPlan {
            decisions: findings.iter().map(decide).collect(),
        }
    }
}
pub fn decide(finding: &Finding) -> Decision {
    if finding.confidence >= 0.89 && finding.end > finding.start {
        Decision::Replace
    } else {
        Decision::Abstain
    }
}
pub fn all_replaceable(findings: &[Finding]) -> bool {
    findings.iter().all(|f| decide(f) == Decision::Replace)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn low_confidence_abstains() {
        let f = Finding {
            event: 0,
            start: 0,
            end: 1,
            kind: "name".into(),
            original: "x".into(),
            confidence: 0.2,
            detector: "x".into(),
        };
        assert_eq!(decide(&f), Decision::Abstain);
    }
}
