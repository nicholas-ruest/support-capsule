#![forbid(unsafe_code)]
use capsule_fingerprint::hex;
use std::collections::BTreeMap;
use thiserror::Error;

pub const FRAME_BYTES: usize = 180;
pub const MAX_FRAMES: usize = 4096;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum FrameError {
    #[error("malformed transfer frame")]
    Malformed,
    #[error("duplicate transfer frame")]
    Duplicate,
    #[error("incomplete transfer frame set")]
    Incomplete,
    #[error("transfer digest mismatch")]
    Digest,
}

pub fn frames(payload: &str) -> Vec<String> {
    if payload.is_empty() {
        return Vec::new();
    }
    let chars: Vec<char> = payload.chars().collect();
    let total = chars.len().div_ceil(FRAME_BYTES);
    let digest = hex(payload);
    chars
        .chunks(FRAME_BYTES)
        .enumerate()
        .map(|(i, c)| {
            format!(
                "SC1:{}/{total}:{digest}:{}",
                i + 1,
                c.iter().collect::<String>()
            )
        })
        .collect()
}

pub fn reassemble(frames: &[String]) -> Result<String, FrameError> {
    if frames.is_empty() {
        return Err(FrameError::Incomplete);
    }
    let mut parts = BTreeMap::new();
    let mut expected_total = None;
    let mut expected_digest: Option<&str> = None;
    for frame in frames {
        let mut split = frame.splitn(4, ':');
        if split.next() != Some("SC1") {
            return Err(FrameError::Malformed);
        }
        let position = split.next().ok_or(FrameError::Malformed)?;
        let digest = split.next().ok_or(FrameError::Malformed)?;
        let chunk = split.next().ok_or(FrameError::Malformed)?;
        let (index, total) = position.split_once('/').ok_or(FrameError::Malformed)?;
        let index: usize = index.parse().map_err(|_| FrameError::Malformed)?;
        let total: usize = total.parse().map_err(|_| FrameError::Malformed)?;
        if index == 0
            || index > total
            || total == 0
            || total > MAX_FRAMES
            || chunk.chars().count() > FRAME_BYTES
        {
            return Err(FrameError::Malformed);
        }
        if expected_total
            .replace(total)
            .is_some_and(|old| old != total)
        {
            return Err(FrameError::Malformed);
        }
        if expected_digest
            .replace(digest)
            .is_some_and(|old| old != digest)
        {
            return Err(FrameError::Malformed);
        }
        if parts.insert(index, chunk).is_some() {
            return Err(FrameError::Duplicate);
        }
    }
    let total = expected_total.ok_or(FrameError::Incomplete)?;
    if parts.len() != total {
        return Err(FrameError::Incomplete);
    }
    let payload = (1..=total)
        .map(|index| parts.get(&index).copied().ok_or(FrameError::Incomplete))
        .collect::<Result<String, _>>()?;
    if hex(&payload) != expected_digest.unwrap_or_default() {
        return Err(FrameError::Digest);
    }
    Ok(payload)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn out_of_order_frames_reassemble_and_duplicates_reject() {
        let mut f = frames(&"x".repeat(400));
        assert_eq!(f.len(), 3);
        f.reverse();
        assert_eq!(reassemble(&f).unwrap(), "x".repeat(400));
        f.push(f[0].clone());
        assert_eq!(reassemble(&f), Err(FrameError::Duplicate));
    }
    #[test]
    fn tamper_rejects() {
        let mut f = frames("payload");
        f[0].push('x');
        assert_eq!(reassemble(&f), Err(FrameError::Digest));
    }

    #[test]
    fn restored_frames_enforce_chunk_and_count_bounds() {
        let digest = hex("x");
        assert_eq!(
            reassemble(&[format!("SC1:1/1:{digest}:{}", "x".repeat(FRAME_BYTES + 1))]),
            Err(FrameError::Malformed)
        );
        assert_eq!(
            reassemble(&[format!("SC1:1/{}:{digest}:x", MAX_FRAMES + 1)]),
            Err(FrameError::Malformed)
        );
    }
}
