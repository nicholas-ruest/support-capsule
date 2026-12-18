#![forbid(unsafe_code)]
use capsule_contract::Quality;
pub fn measure(
    detected: usize,
    replaced: usize,
    retained_fields: usize,
    source_events: usize,
    output_events: usize,
    abstained: bool,
) -> Quality {
    let structure_retention_ratio = if source_events == 0 {
        0.0
    } else {
        (output_events.min(source_events) as f64 / source_events as f64).clamp(0.0, 1.0)
    };
    Quality {
        detected,
        replaced,
        retained_fields,
        structure_retention_ratio,
        abstained,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ratio_is_bounded() {
        assert_eq!(measure(0, 0, 0, 2, 2, false).structure_retention_ratio, 1.0);
    }
}
