#![forbid(unsafe_code)]
use capsule_contract::Finding;
use std::collections::BTreeMap;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cluster {
    pub kind: String,
    pub original: String,
    pub events: Vec<usize>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntityRegistry {
    pub clusters: Vec<Cluster>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntityEvent {
    EntityRegistered,
}
pub trait EntityRegistryPort {
    fn register(&self, findings: &[Finding]) -> EntityRegistry;
}
pub struct LocalEntityRegistry;
impl EntityRegistryPort for LocalEntityRegistry {
    fn register(&self, findings: &[Finding]) -> EntityRegistry {
        EntityRegistry {
            clusters: cluster(findings),
        }
    }
}
pub fn cluster(findings: &[Finding]) -> Vec<Cluster> {
    let mut map: BTreeMap<(String, String), Vec<usize>> = BTreeMap::new();
    for f in findings {
        map.entry((f.kind.clone(), f.original.clone()))
            .or_default()
            .push(f.event);
    }
    map.into_iter()
        .map(|((kind, original), mut events)| {
            events.sort_unstable();
            events.dedup();
            Cluster {
                kind,
                original,
                events,
            }
        })
        .collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    use capsule_contract::Finding;
    #[test]
    fn merges_repeated_identity() {
        let mk = |e| Finding {
            event: e,
            start: 0,
            end: 1,
            kind: "email".into(),
            original: "a@b.co".into(),
            confidence: 1.0,
            detector: "x".into(),
        };
        assert_eq!(cluster(&[mk(0), mk(2)]).pop().unwrap().events, vec![0, 2]);
    }
}
