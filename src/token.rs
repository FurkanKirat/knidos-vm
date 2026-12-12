use std::cmp::{max, min};
use std::fmt::{self, Formatter};

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum TokenKind {
    Integer(i64), Float(f64),
    Plus, Minus, Star, Slash,
    LParen, RParen,
    Eof
}

impl fmt::Display for TokenKind {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self{
            TokenKind::Integer(i) => write!(f, "{}", i),
            TokenKind::Float(fl) => write!(f, "{}", fl),
            TokenKind::Plus => write!(f, "+"),
            TokenKind::Minus => write!(f, "-"),
            TokenKind::Star => write!(f, "*"),
            TokenKind::Slash => write!(f, "/"),
            TokenKind::LParen => write!(f, "("),
            TokenKind::RParen => write!(f, ")"),
            TokenKind::Eof => write!(f, "end of input"),
        }
    }
}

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

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Token{
    pub kind: TokenKind,
    pub span: Span
}