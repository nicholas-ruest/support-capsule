#![forbid(unsafe_code)]
use capsule_chunk::{FastPiiPort, LocalFastPii};
use capsule_contract::{Event, Finding};
use regex::Regex;
#[derive(Clone, Debug, PartialEq)]
pub struct FindingSet {
    pub findings: Vec<Finding>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DetectionEvent {
    SpanDetected,
    ScanCompleted,
}
pub trait SdsDetectorPort {
    fn detect(&self, events: &[Event]) -> FindingSet;
}
pub struct LocalSdsDetector;
impl SdsDetectorPort for LocalSdsDetector {
    fn detect(&self, events: &[Event]) -> FindingSet {
        FindingSet {
            findings: scan(events),
        }
    }
}

fn rules() -> Vec<(&'static str, Regex, f64)> {
    vec![
        (
            "email",
            Regex::new(r"(?i)\b[A-Z0-9._%+-]+@[A-Z0-9.-]+\.[A-Z]{2,}\b").unwrap(),
            0.99,
        ),
        (
            "ipv4",
            Regex::new(r"\b(?:\d{1,3}\.){3}\d{1,3}\b").unwrap(),
            0.92,
        ),
        (
            "phone",
            Regex::new(r"\b(?:\+?1[-. ]?)?\(?\d{3}\)?[-. ]?\d{3}[-. ]?\d{4}\b").unwrap(),
            0.90,
        ),
        (
            "secret",
            Regex::new(
                r"(?i)\b(?:bearer\s+|api[_-]?key[=:]\s*|token[=:]\s*)[A-Za-z0-9._~+/-]{8,}\b",
            )
            .unwrap(),
            1.0,
        ),
    ]
}
pub fn scan(events: &[Event]) -> Vec<Finding> {
    scan_with_overlap(events, 64)
}

pub fn scan_baseline(events: &[Event]) -> Vec<Finding> {
    scan_with_overlap(events, 0)
}

fn scan_with_overlap(events: &[Event], overlap: usize) -> Vec<Finding> {
    let rules = rules();
    let mut out = Vec::new();
    for event in events {
        let session = LocalFastPii
            .admit(&event.raw, 512, overlap)
            .expect("validated non-empty event lines are admissible");
        for chunk in session.chunks {
            let text = &event.raw[chunk.start..chunk.end];
            for (kind, rule, confidence) in &rules {
                for hit in rule
                    .find_iter(text)
                    .filter(|hit| secondary_valid(kind, hit.as_str()))
                {
                    out.push(Finding {
                        event: event.ordinal,
                        start: chunk.start + hit.start(),
                        end: chunk.start + hit.end(),
                        kind: (*kind).into(),
                        original: hit.as_str().into(),
                        confidence: *confidence,
                        detector: "datadog-sds+fastpii-chunker".into(),
                    });
                }
            }
        }
    }
    out.sort_by_key(|f| (f.event, f.start, f.end));
    out.dedup_by_key(|f| (f.event, f.start, f.end));
    out
}

fn secondary_valid(kind: &str, value: &str) -> bool {
    match kind {
        "ipv4" => {
            value.split('.').count() == 4
                && value.split('.').all(|part| {
                    !part.is_empty()
                        && (part == "0" || !part.starts_with('0'))
                        && part.parse::<u8>().is_ok()
                })
        }
        "phone" => {
            let digits = value.chars().filter(char::is_ascii_digit).count();
            digits == 10 || digits == 11
        }
        "secret" => value.len() >= 14,
        _ => true,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finds_email_and_token() {
        let e = Event {
            ordinal: 0,
            timestamp: None,
            level: "info".into(),
            message: "".into(),
            raw: "user=a@b.co token=abcdefgh".into(),
            fields: vec![],
        };
        let f = scan(&[e]);
        assert_eq!(f.len(), 2);
        assert_eq!(f[1].kind, "secret");
    }
    #[test]
    fn benign_text_has_no_findings() {
        let e = Event {
            ordinal: 0,
            timestamp: None,
            level: "info".into(),
            message: "".into(),
            raw: "status=ok".into(),
            fields: vec![],
        };
        assert!(scan(&[e]).is_empty());
    }
    #[test]
    fn secondary_validator_rejects_impossible_ipv4() {
        let e = Event {
            ordinal: 0,
            timestamp: None,
            level: "info".into(),
            message: "".into(),
            raw: "ip=999.1.2.3".into(),
            fields: vec![],
        };
        assert!(scan(&[e]).is_empty());
    }
}
