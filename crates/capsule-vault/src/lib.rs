#![forbid(unsafe_code)]
use capsule_classify::Cluster;
use capsule_contract::Entity;
use capsule_fingerprint::hex;
pub fn private_digest(clusters: &[Cluster], entities: &[Entity]) -> String {
    let mut pairs: Vec<String> = clusters
        .iter()
        .zip(entities)
        .map(|(c, e)| format!("{}={}", e.pseudonym, c.original))
        .collect();
    pairs.sort();
    hex(pairs.join("\n"))
}
pub fn mapping_count(clusters: &[Cluster]) -> usize {
    clusters.len()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn digest_changes_with_private_value() {
        let a = Cluster {
            kind: "email".into(),
            original: "a@b.co".into(),
            events: vec![0],
        };
        let b = Cluster {
            original: "c@d.co".into(),
            ..a.clone()
        };
        let e = Entity {
            id: "e1".into(),
            kind: "email".into(),
            pseudonym: "x".into(),
            events: vec![0],
        };
        assert_ne!(
            private_digest(&[a], &[e.clone()]),
            private_digest(&[b], &[e])
        );
    }
}
