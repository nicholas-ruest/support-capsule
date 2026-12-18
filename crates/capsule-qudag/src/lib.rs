#![forbid(unsafe_code)]
use capsule_fingerprint::hex;
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct DagNode {
    pub id: String,
    pub parent: Option<String>,
    pub kind: String,
}
pub fn chain(parts: &[(&str, &str)]) -> Vec<DagNode> {
    let mut parent: Option<String> = None;
    let mut out = Vec::new();
    for (kind, value) in parts {
        let id = hex(format!(
            "{}\0{}\0{}",
            parent.as_deref().unwrap_or("root"),
            kind,
            value
        ));
        out.push(DagNode {
            id: id.clone(),
            parent: parent.clone(),
            kind: (*kind).into(),
        });
        parent = Some(id);
    }
    out
}
pub fn root(nodes: &[DagNode]) -> Option<String> {
    nodes.last().map(|n| n.id.clone())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tamper_changes_root() {
        assert_ne!(root(&chain(&[("a", "1")])), root(&chain(&[("a", "2")])));
    }
}
