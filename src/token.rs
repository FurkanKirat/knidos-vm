use std::cmp::{max, min};
use std::fmt::{self, Formatter};

#[derive(Clone, Debug, PartialEq)]
pub enum TokenKind {
    Integer(i64), Float(f64), Bool(bool),
    Identifier(String), Keyword(Keyword),
    Plus, Minus, Star, Slash, Assignment, 
    Equals, Greater, Less, GreaterEq, LessEq, Not, NotEq,
    LParen, RParen,
    Eof
}

#[derive(Clone, Debug, PartialEq, Copy)]
pub enum Keyword{
    Let
}

impl fmt::Display for Keyword {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Keyword::Let => write!(f, "let")
        }
    }
}

impl fmt::Display for TokenKind {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self{
            TokenKind::Integer(i) => write!(f, "{}", i),
            TokenKind::Float(fl) => write!(f, "{}", fl),
            TokenKind::Identifier(s) => write!(f, "{}", s),
            TokenKind::Keyword(k) => write!(f, "{}", k),
            TokenKind::Plus => write!(f, "+"),
            TokenKind::Minus => write!(f, "-"),
            TokenKind::Star => write!(f, "*"),
            TokenKind::Slash => write!(f, "/"),
            TokenKind::LParen => write!(f, "("),
            TokenKind::RParen => write!(f, ")"),
            TokenKind::Eof => write!(f, "end of input"),
            TokenKind::Assignment => write!(f, "="),
            TokenKind::Bool(b) => write!(f, "{}", b),
            TokenKind::Equals => write!(f, "=="),
            TokenKind::Greater => write!(f, ">"),
            TokenKind::Less => write!(f, "<"),
            TokenKind::GreaterEq => write!(f, ">="),
            TokenKind::LessEq => write!(f, "<="),
            TokenKind::Not => write!(f, "!"),
            TokenKind::NotEq => write!(f, "!="),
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

#[derive(Clone, Debug, PartialEq)]
pub struct Token{
    pub kind: TokenKind,
    pub span: Span
}