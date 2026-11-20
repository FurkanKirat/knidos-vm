#[derive(Copy, Clone, Debug, PartialEq)]
pub enum TokenKind {
    Integer(i64), Float(f64),
    Plus, Minus, Star, Slash,
    LParen, RParen,
    Eof
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Span{
    pub start: usize,
    pub end: usize
}
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Token{
    pub kind: TokenKind,
    pub span: Span
}