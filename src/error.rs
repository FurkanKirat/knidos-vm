use crate::token::Span;

#[derive(Debug, PartialEq)]
pub enum LexError{
    UnexpectedChar { ch: char, index: usize },
    InvalidNumber { span: Span }
}