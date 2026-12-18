#![forbid(unsafe_code)]
use capsule_contract::ExportEligibility;
use serde::Serialize;
use std::collections::BTreeSet;

#[derive(Clone)]
struct Fixture {
    text: String,
    occurrences: Vec<(usize, String, String)>,
    email_events: Vec<usize>,
}

#[derive(Serialize)]
struct Metrics {
    calibration_fixtures: usize,
    held_out_fixtures: usize,
    preregistration_hash: String,
    held_out_hash: String,
    baseline_recall: f64,
    candidate_recall: f64,
    candidate_precision: f64,
    gain_points: f64,
    serialized_export_leaks: usize,
    repeated_identity_mismatches: usize,
    event_edge_mismatches: usize,
    manual_review_rate: f64,
    passed: bool,
}

fn fixture(seed: usize) -> Fixture {
    let email = format!("operator{seed}@example.com");
    let ip = format!(
        "10.{}.{}.{}",
        seed % 240 + 1,
        (seed * 3) % 240 + 1,
        (seed * 7) % 240 + 1
    );
    let secret = format!("token=SC{:08}abcdefgh", seed);
    let prefix = if seed % 2 == 0 {
        format!("{} {email} {} ", "x".repeat(505), "y".repeat(489))
    } else {
        format!("{email} ")
    };
    let text = match seed % 3 {
        0 => format!("{prefix}{ip}\nlevel=info user={email} {secret} status=recovered"),
        1 => format!("{{\"level\":\"error\",\"message\":\"{prefix}{ip}\"}}\n{{\"level\":\"info\",\"message\":\"user {email} {secret}\"}}"),
        _ => format!("{prefix}{ip}\nrecovered request for {email} with {secret}"),
    };
    Fixture {
        text,
        occurrences: vec![
            (0, "email".into(), email.clone()),
            (0, "ipv4".into(), ip),
            (1, "email".into(), email),
            (1, "secret".into(), secret),
        ],
        email_events: vec![0, 1],
    }
}

fn corpus_hash(range: std::ops::Range<usize>) -> String {
    let corpus = range
        .map(|seed| fixture(seed).text)
        .collect::<Vec<_>>()
        .join("\n--fixture--\n");
    capsule_fingerprint::hex(corpus)
}

fn exact_matches(
    expected: &[(usize, String, String)],
    observed: &BTreeSet<(usize, String, String)>,
) -> usize {
    expected
        .iter()
        .filter(|occurrence| observed.contains(*occurrence))
        .count()
}

fn main() {
    let preregistration_hash = corpus_hash(0..12);
    let held_out_hash = corpus_hash(100..136);
    let mut baseline_true = 0;
    let mut candidate_true = 0;
    let mut candidate_total = 0;
    let mut expected_total = 0;
    let mut leaks = 0;
    let mut identity_mismatches = 0;
    let mut edge_mismatches = 0;
    let mut review_required = 0;

    for seed in 100..136 {
        let fixture = fixture(seed);
        let (_, events) = capsule_format::parse(&fixture.text).expect("fixture must parse");
        let baseline: BTreeSet<(usize, String, String)> = capsule_detect::scan_baseline(&events)
            .into_iter()
            .map(|finding| (finding.event, finding.kind, finding.original))
            .collect();
        baseline_true += exact_matches(&fixture.occurrences, &baseline);

        let candidate_findings: BTreeSet<(usize, String, String)> = capsule_detect::scan(&events)
            .into_iter()
            .map(|finding| (finding.event, finding.kind, finding.original))
            .collect();

        let candidate = capsule_app::process(&fixture.text, "held-out-fixed-salt")
            .expect("fixture must process");
        candidate_true += exact_matches(&fixture.occurrences, &candidate_findings);
        candidate_total += candidate_findings.len();
        expected_total += fixture.occurrences.len();

        let exported = capsule_export::json(&candidate).expect("capsule must serialize");
        leaks += fixture
            .occurrences
            .iter()
            .filter(|(_, _, raw)| exported.contains(raw))
            .count();

        let email = candidate
            .entities
            .iter()
            .find(|entity| entity.kind == "email");
        if email.map(|entity| entity.events.as_slice()) != Some(fixture.email_events.as_slice()) {
            identity_mismatches += 1;
        }
        let expected_edges = fixture.email_events.windows(2).count();
        let actual_edges = email.map_or(0, |entity| entity.events.windows(2).count());
        if expected_edges != actual_edges {
            edge_mismatches += 1;
        }
        if candidate.export_eligibility != ExportEligibility::Ready {
            review_required += 1;
        }
    }

    let baseline_recall = baseline_true as f64 / expected_total as f64;
    let candidate_recall = candidate_true as f64 / expected_total as f64;
    let candidate_precision = candidate_true as f64 / candidate_total as f64;
    let gain_points = (candidate_recall - baseline_recall) * 100.0;
    let manual_review_rate = review_required as f64 / 36.0;
    let passed = preregistration_hash
        == "f00d1651da77aee157cc2c4d1dcb00a459e3945b1cfac6141e9aca74e5e979dc"
        && held_out_hash == "e4457cc5fc0e72085f0ba04d3bdbbb8f3a97d68b0c92e1e7c37869558585f797"
        && gain_points >= 15.0
        && candidate_precision >= 0.98
        && leaks == 0
        && identity_mismatches == 0
        && edge_mismatches == 0
        && manual_review_rate <= 0.20;
    let metrics = Metrics {
        calibration_fixtures: 12,
        held_out_fixtures: 36,
        preregistration_hash,
        held_out_hash,
        baseline_recall,
        candidate_recall,
        candidate_precision,
        gain_points,
        serialized_export_leaks: leaks,
        repeated_identity_mismatches: identity_mismatches,
        event_edge_mismatches: edge_mismatches,
        manual_review_rate,
        passed,
    };
    println!("{}", serde_json::to_string_pretty(&metrics).unwrap());
    if !metrics.passed {
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn calibration_and_evaluation_are_disjoint() {
        assert_ne!(fixture(0).text, fixture(100).text);
        assert_ne!(corpus_hash(0..12), corpus_hash(100..112));
    }

    #[test]
    fn exact_scoring_does_not_let_one_email_satisfy_two() {
        let expected = vec![
            (0, "email".into(), "one@example.com".into()),
            (0, "email".into(), "two@example.com".into()),
        ];
        let observed = BTreeSet::from([(0, "email".into(), "one@example.com".into())]);
        assert_eq!(exact_matches(&expected, &observed), 1);
    }
}
