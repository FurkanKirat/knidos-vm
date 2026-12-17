use std::cmp::{max, min};

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Span{
    pub start: usize,
    pub end: usize
}

impl Span{
    pub fn merge(&self, other: Span) ->Self{
        Span{
            start: min(self.start, other.start),
            end: max(self.end, other.end)
        }
    }
}