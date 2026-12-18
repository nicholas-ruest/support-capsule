#![forbid(unsafe_code)]
use capsule_contract::Event;
pub fn arrival_order(events: &[Event]) -> Vec<usize> {
    events.iter().map(|e| e.ordinal).collect()
}
pub fn monotonic(events: &[Event]) -> bool {
    events.windows(2).all(|w| w[0].ordinal < w[1].ordinal)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preserves_arrival_not_untrusted_timestamp() {
        let mk = |o, t: &str| Event {
            ordinal: o,
            timestamp: Some(t.into()),
            level: "i".into(),
            message: "".into(),
            raw: "".into(),
            fields: vec![],
        };
        assert_eq!(arrival_order(&[mk(0, "z"), mk(1, "a")]), vec![0, 1]);
    }
}
