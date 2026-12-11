use crate::token::{Span, TokenKind};

#[derive(Debug, PartialEq)]
pub enum LexError{
    UnexpectedChar { ch: char, index: usize },
    InvalidNumber { span: Span }
}

#[derive(Debug, PartialEq)]
pub enum ParseError{
    End{span: Span},
    UnexpectedToken{ expected: TokenKind, found: TokenKind, span: Span },
    ExpectedExpression{ found: TokenKind, span: Span }
}