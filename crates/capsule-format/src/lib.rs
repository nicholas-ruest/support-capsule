#![forbid(unsafe_code)]
use capsule_contract::{Event, Field};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum FormatError {
    #[error("line {0} is malformed JSON")]
    Json(usize),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventBatch {
    pub format: String,
    pub events: Vec<Event>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormatEvent {
    FormatClassified,
    FormatRejected,
}
pub trait FormatProbePort {
    fn classify(&self, input: &str) -> Result<EventBatch, FormatError>;
}
pub struct LocalFormatProbe;
impl FormatProbePort for LocalFormatProbe {
    fn classify(&self, input: &str) -> Result<EventBatch, FormatError> {
        parse(input).map(|(format, events)| EventBatch { format, events })
    }
}
pub fn parse(input: &str) -> Result<(String, Vec<Event>), FormatError> {
    let mut events = Vec::new();
    let format = input
        .lines()
        .find(|l| !l.trim().is_empty())
        .map(|line| {
            if line.trim_start().starts_with('{') {
                "jsonl"
            } else if line.split_whitespace().any(|p| p.contains('=')) {
                "logfmt"
            } else {
                "plain"
            }
        })
        .unwrap_or("plain")
        .to_string();
    for (ordinal, raw) in input.lines().enumerate() {
        if raw.trim().is_empty() {
            continue;
        }
        let (timestamp, level, message, fields) = match format.as_str() {
            "jsonl" => {
                let value: serde_json::Value =
                    serde_json::from_str(raw).map_err(|_| FormatError::Json(ordinal + 1))?;
                let object = value.as_object().ok_or(FormatError::Json(ordinal + 1))?;
                let timestamp = object
                    .get("@timestamp")
                    .or_else(|| object.get("timestamp"))
                    .and_then(|v| v.as_str())
                    .map(str::to_owned);
                let level = object
                    .get("log.level")
                    .or_else(|| object.get("level"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("info")
                    .to_owned();
                let message = object
                    .get("message")
                    .and_then(|v| v.as_str())
                    .unwrap_or(raw)
                    .to_owned();
                let fields = object
                    .iter()
                    .filter(|(_, v)| v.is_string())
                    .map(|(k, v)| Field {
                        key: k.clone(),
                        value: v.as_str().unwrap_or_default().to_owned(),
                    })
                    .collect();
                (timestamp, level, message, fields)
            }
            "logfmt" => {
                let mut fields = Vec::new();
                for part in raw.split_whitespace() {
                    if let Some((k, v)) = part.split_once('=') {
                        fields.push(Field {
                            key: k.to_owned(),
                            value: v.trim_matches('"').to_owned(),
                        });
                    }
                }
                let timestamp = fields
                    .iter()
                    .find(|f| f.key == "ts" || f.key == "timestamp")
                    .map(|f| f.value.clone());
                let level = fields
                    .iter()
                    .find(|f| f.key == "level")
                    .map(|f| f.value.clone())
                    .unwrap_or_else(|| "info".into());
                (timestamp, level, raw.to_owned(), fields)
            }
            _ => (None, "info".into(), raw.to_owned(), Vec::new()),
        };
        events.push(Event {
            ordinal,
            timestamp,
            level,
            message,
            raw: raw.to_owned(),
            fields,
        });
    }
    Ok((format, events))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_jsonl() {
        let (_, e) = parse(r#"{"level":"warn","message":"hello"}"#).unwrap();
        assert_eq!(e[0].level, "warn");
    }
    #[test]
    fn rejects_malformed_json() {
        assert_eq!(parse("{oops").unwrap_err(), FormatError::Json(1));
    }
}
