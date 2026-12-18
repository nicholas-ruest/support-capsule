#![forbid(unsafe_code)]
use capsule_classify::Cluster;
use capsule_contract::{Entity, Event, Finding};
use capsule_policy::{decide, Decision};
use std::collections::BTreeMap;

pub fn apply(
    events: &[Event],
    findings: &[Finding],
    clusters: &[Cluster],
    entities: &[Entity],
) -> (String, usize) {
    let mut lookup = BTreeMap::new();
    for (c, e) in clusters.iter().zip(entities) {
        lookup.insert((c.kind.clone(), c.original.clone()), e.pseudonym.clone());
    }
    let mut by_event: BTreeMap<usize, Vec<&Finding>> = BTreeMap::new();
    for f in findings {
        if decide(f) == Decision::Replace {
            by_event.entry(f.event).or_default().push(f);
        }
    }
    let mut lines = Vec::new();
    let mut replaced = 0;
    for event in events {
        let mut line = event.raw.clone();
        let mut hits = by_event.remove(&event.ordinal).unwrap_or_default();
        hits.sort_by_key(|f| std::cmp::Reverse(f.start));
        for f in hits {
            if let Some(p) = lookup.get(&(f.kind.clone(), f.original.clone())) {
                if line.get(f.start..f.end) == Some(f.original.as_str()) {
                    line.replace_range(f.start..f.end, p);
                    replaced += 1;
                }
            }
        }
        lines.push(line);
    }
    (lines.join("\n"), replaced)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn replaces_from_end_without_offset_drift() {
        let e = Event {
            ordinal: 0,
            timestamp: None,
            level: "info".into(),
            message: "".into(),
            raw: "a@b.co a@b.co".into(),
            fields: vec![],
        };
        let f = vec![
            Finding {
                event: 0,
                start: 0,
                end: 6,
                kind: "email".into(),
                original: "a@b.co".into(),
                confidence: 1.0,
                detector: "x".into(),
            },
            Finding {
                event: 0,
                start: 7,
                end: 13,
                kind: "email".into(),
                original: "a@b.co".into(),
                confidence: 1.0,
                detector: "x".into(),
            },
        ];
        let c = vec![Cluster {
            kind: "email".into(),
            original: "a@b.co".into(),
            events: vec![0],
        }];
        let n = vec![Entity {
            id: "e1".into(),
            kind: "email".into(),
            pseudonym: "<EMAIL_x>".into(),
            events: vec![0],
        }];
        assert_eq!(apply(&[e], &f, &c, &n).0, "<EMAIL_x> <EMAIL_x>");
    }
}
