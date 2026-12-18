#![forbid(unsafe_code)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chunk {
    pub start: usize,
    pub end: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdmissionState {
    Admitted,
    Cancelled,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChunkSession {
    pub state: AdmissionState,
    pub chunks: Vec<Chunk>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SegmentationEvent {
    RequestAdmitted,
    RequestCancelled,
}
pub trait FastPiiPort {
    fn admit(
        &self,
        input: &str,
        max_bytes: usize,
        overlap: usize,
    ) -> Result<ChunkSession, &'static str>;
}
pub struct LocalFastPii;
impl FastPiiPort for LocalFastPii {
    fn admit(
        &self,
        input: &str,
        max_bytes: usize,
        overlap: usize,
    ) -> Result<ChunkSession, &'static str> {
        ChunkSession::admit(input, max_bytes, overlap)
    }
}

impl ChunkSession {
    pub fn admit(input: &str, max_bytes: usize, overlap: usize) -> Result<Self, &'static str> {
        if input.is_empty() || max_bytes == 0 {
            return Err("empty or zero-sized request");
        }
        Ok(Self {
            state: AdmissionState::Admitted,
            chunks: plan_overlapping(input, max_bytes, overlap),
        })
    }

    pub fn cancel(&mut self) {
        self.state = AdmissionState::Cancelled;
        self.chunks.clear();
    }
}
pub fn plan(input: &str, max_bytes: usize) -> Vec<Chunk> {
    if input.is_empty() || max_bytes == 0 {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut start = 0;
    for (idx, ch) in input.char_indices() {
        let next = idx + ch.len_utf8();
        if next - start > max_bytes {
            out.push(Chunk { start, end: idx });
            start = idx;
        }
    }
    if start < input.len() {
        out.push(Chunk {
            start,
            end: input.len(),
        });
    }
    out
}

pub fn plan_overlapping(input: &str, max_bytes: usize, overlap: usize) -> Vec<Chunk> {
    let base = plan(input, max_bytes);
    if base.len() < 2 || overlap == 0 {
        return base;
    }
    base.into_iter()
        .enumerate()
        .map(|(index, chunk)| {
            if index == 0 {
                chunk
            } else {
                let mut start = chunk.start.saturating_sub(overlap);
                while !input.is_char_boundary(start) {
                    start += 1;
                }
                Chunk {
                    start,
                    end: chunk.end,
                }
            }
        })
        .collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preserves_utf8_boundaries() {
        let s = "αβγδ";
        for c in plan(s, 5) {
            assert!(s.get(c.start..c.end).is_some());
        }
    }
    #[test]
    fn empty_is_no_work() {
        assert!(plan("", 4).is_empty());
    }
    #[test]
    fn overlap_recovers_boundary_context() {
        let chunks = plan_overlapping(&"x".repeat(600), 512, 64);
        assert_eq!(chunks[1].start, 448);
    }
    #[test]
    fn cancelled_session_releases_planned_work() {
        let mut session = ChunkSession::admit("hello", 4, 1).unwrap();
        session.cancel();
        assert_eq!(session.state, AdmissionState::Cancelled);
        assert!(session.chunks.is_empty());
    }
}
