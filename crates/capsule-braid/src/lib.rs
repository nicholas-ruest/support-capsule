#![forbid(unsafe_code)]
use capsule_contract::{BraidNode, Entity};
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BraidAggregate {
    pub nodes: Vec<BraidNode>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BraidEvent {
    BraidWoven,
}
pub trait RashTimelinePort {
    fn project(&self, entities: &[Entity]) -> BraidAggregate;
}
pub struct LocalRashTimeline;
impl RashTimelinePort for LocalRashTimeline {
    fn project(&self, entities: &[Entity]) -> BraidAggregate {
        BraidAggregate {
            nodes: weave(entities),
        }
    }
}
pub fn weave(entities: &[Entity]) -> Vec<BraidNode> {
    entities
        .iter()
        .enumerate()
        .flat_map(|(lane, e)| {
            e.events.iter().map(move |event| BraidNode {
                entity: e.id.clone(),
                event: *event,
                lane,
            })
        })
        .collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_lane_per_identity() {
        let e = Entity {
            id: "e1".into(),
            kind: "email".into(),
            pseudonym: "x".into(),
            events: vec![0, 2],
        };
        assert!(weave(&[e]).iter().all(|n| n.lane == 0));
    }
}
