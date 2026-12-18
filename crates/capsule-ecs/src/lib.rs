#![forbid(unsafe_code)]
use capsule_contract::{Event, Field};
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventSemantics {
    pub retained_fields: usize,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SemanticsEvent {
    EventsNormalized,
}
pub trait EcsPort {
    fn normalize_batch(&self, events: &mut [Event]) -> EventSemantics;
}
pub struct LocalEcs;
impl EcsPort for LocalEcs {
    fn normalize_batch(&self, events: &mut [Event]) -> EventSemantics {
        EventSemantics {
            retained_fields: normalize(events),
        }
    }
}
pub fn normalize(events: &mut [Event]) -> usize {
    let mut retained = 0;
    for event in events {
        for Field { key, .. } in &mut event.fields {
            *key = match key.as_str() {
                "ts" | "timestamp" => "@timestamp".into(),
                "level" | "severity" => "log.level".into(),
                "msg" => "message".into(),
                other => other.to_owned(),
            };
            retained += 1;
        }
    }
    retained
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn maps_level_to_ecs() {
        let mut e = vec![Event {
            ordinal: 0,
            timestamp: None,
            level: "i".into(),
            message: "".into(),
            raw: "".into(),
            fields: vec![Field {
                key: "level".into(),
                value: "warn".into(),
            }],
        }];
        normalize(&mut e);
        assert_eq!(e[0].fields[0].key, "log.level");
    }
}
