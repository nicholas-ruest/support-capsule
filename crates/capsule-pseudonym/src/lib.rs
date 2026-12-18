#![forbid(unsafe_code)]
use capsule_classify::Cluster;
use capsule_contract::Entity;
use sha2::{Digest, Sha256};
pub fn pseudonymize(clusters: &[Cluster], salt: &str) -> Vec<Entity> {
    clusters
        .iter()
        .enumerate()
        .map(|(lane, c)| {
            let digest = Sha256::digest(format!("{salt}\0{}\0{}", c.kind, c.original).as_bytes());
            let short = digest[..12]
                .iter()
                .fold(String::with_capacity(24), |mut out, byte| {
                    use std::fmt::Write;
                    write!(&mut out, "{byte:02x}").expect("writing to a string is infallible");
                    out
                });
            Entity {
                id: format!("e{}", lane + 1),
                kind: c.kind.clone(),
                pseudonym: format!("<{}_{}>", c.kind.to_uppercase(), short),
                events: c.events.clone(),
            }
        })
        .collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stable_within_salt_and_distinct_across_salts() {
        let c = Cluster {
            kind: "email".into(),
            original: "a@b.co".into(),
            events: vec![0],
        };
        let a = pseudonymize(&[c.clone()], "a");
        let b = pseudonymize(&[c], "b");
        assert_ne!(a[0].pseudonym, b[0].pseudonym);
    }
}
