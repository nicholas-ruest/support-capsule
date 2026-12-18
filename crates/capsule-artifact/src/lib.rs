#![forbid(unsafe_code)]
use capsule_qudag::{root, DagNode};
use serde::{Deserialize, Serialize};
#[derive(Serialize)]
struct Manifest<'a> {
    schema: &'static str,
    product: &'static str,
    root: Option<String>,
    payload_digest: &'a str,
    nodes: &'a [DagNode],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredManifest {
    schema: String,
    product: String,
    root: Option<String>,
    payload_digest: String,
    nodes: Vec<DagNode>,
}

pub fn verify_manifest(encoded: &str, payload_digest: &str) -> bool {
    serde_json::from_str::<StoredManifest>(encoded).is_ok_and(|manifest| {
        manifest.schema == "support-capsule/v1"
            && manifest.product == "Support Capsule"
            && manifest.payload_digest == payload_digest
            && manifest.nodes.len() == 3
            && manifest.nodes.iter().map(|node| node.kind.as_str()).eq([
                "source",
                "sanitized",
                "private-vault",
            ])
            && manifest.nodes.iter().enumerate().all(|(index, node)| {
                node.parent
                    == index
                        .checked_sub(1)
                        .and_then(|prior| manifest.nodes.get(prior))
                        .map(|prior| prior.id.clone())
            })
            && manifest.root == root(&manifest.nodes)
    })
}
pub fn manifest(nodes: &[DagNode], payload_digest: &str) -> String {
    serde_json::to_string(&Manifest {
        schema: "support-capsule/v1",
        product: "Support Capsule",
        root: root(nodes),
        payload_digest,
        nodes,
    })
    .expect("serializable")
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn manifest_is_versioned() {
        assert!(manifest(&[], "abc").contains("\"payload_digest\":\"abc\""));
    }

    #[test]
    fn malformed_or_wrong_schema_manifest_rejects() {
        assert!(!verify_manifest("not json abc", "abc"));
        assert!(!verify_manifest(
            r#"{"schema":"support-capsule/v99","product":"Support Capsule","root":null,"payload_digest":"abc","nodes":[]}"#,
            "abc"
        ));
    }
}
