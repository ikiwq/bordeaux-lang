use std::cmp::{max, min};

#[derive(Clone, Copy)]
pub struct Span {
    pub source_id: u32,
    pub line: u32,
    pub start: u32,
    pub len: u32,
}

impl Span {
    pub fn join(&self, other: Span) -> Span {
        let start = min(self.start, other.start);
        let end = max(self.start + self.len, other.start + other.len);

        Span {
            source_id: self.source_id,
            line: min(self.line, other.line),
            start,
            len: end - start,
        }
    }
}
