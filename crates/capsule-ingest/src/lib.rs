#![forbid(unsafe_code)]
use thiserror::Error;
pub const MAX_BYTES: usize = 262_144;
pub const MAX_LINES: usize = 2_000;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum IngestError {
    #[error("input is empty")]
    Empty,
    #[error("input exceeds 256 KiB")]
    TooLarge,
    #[error("input exceeds 2,000 lines")]
    TooManyLines,
    #[error("input contains a NUL byte")]
    Binary,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AcceptedInput<'a> {
    pub text: &'a str,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IntakeEvent {
    InputAccepted,
    InputRejected,
}
pub trait TextInputPort {
    fn admit<'a>(&self, input: &'a str) -> Result<AcceptedInput<'a>, IngestError>;
}
pub struct LocalIntake;
impl TextInputPort for LocalIntake {
    fn admit<'a>(&self, input: &'a str) -> Result<AcceptedInput<'a>, IngestError> {
        validate(input).map(|text| AcceptedInput { text })
    }
}
pub fn validate(input: &str) -> Result<&str, IngestError> {
    if input.trim().is_empty() {
        return Err(IngestError::Empty);
    }
    if input.len() > MAX_BYTES {
        return Err(IngestError::TooLarge);
    }
    if input.lines().count() > MAX_LINES {
        return Err(IngestError::TooManyLines);
    }
    if input.contains('\0') {
        return Err(IngestError::Binary);
    }
    Ok(input)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accepts_log() {
        assert_eq!(validate("ok").unwrap(), "ok");
    }
    #[test]
    fn rejects_binary_without_losing_prior_state() {
        assert_eq!(validate("a\0b"), Err(IngestError::Binary));
    }
}
