use std::fmt::Display;

use crate::{lexer::token::TokenKind, span::Span};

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

#[derive(Debug, PartialEq)]
pub enum RuntimeError{
    DivideByZero {span: Span},
    Overflow {span: Span},
    TypeMismatch {span: Span},
    UndefinedOperator {span: Span}
}

#[derive(Debug, PartialEq)]
pub enum Error{
    LexError(LexError),
    ParseError(ParseError),
    RuntimeError(RuntimeError)
}

impl From<LexError> for Error{
    fn from(value: LexError) -> Self {
        Error::LexError(value)
    }
}

impl From<ParseError> for Error{
    fn from(value: ParseError) -> Self {
        Error::ParseError(value)
    }
}

impl From<RuntimeError> for Error{
    fn from(value: RuntimeError) -> Self {
        Error::RuntimeError(value)
    }
}

impl Error {
    pub fn span(&self) -> Span{
        match self{
            Error::LexError(lex_error) => match lex_error {
                LexError::UnexpectedChar { ch, index } => Span { start: *index, end: *index + ch.len_utf8() },
                LexError::InvalidNumber { span } => *span,
            },
            Error::ParseError(parse_error) => match parse_error{
                ParseError::End { span } => *span,
                ParseError::UnexpectedToken { span, .. } => *span,
                ParseError::ExpectedExpression { span, .. } => *span,
            },
            Error::RuntimeError(runtime_error) => match runtime_error {
                RuntimeError::DivideByZero { span } => *span,
                RuntimeError::Overflow { span } => *span,
                RuntimeError::TypeMismatch { span } => *span,
                RuntimeError::UndefinedOperator { span } => *span,
            },
        }
    }
}

impl Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self{
            Error::LexError(lex_error) => match lex_error {
                LexError::UnexpectedChar { ch, .. } => write!(f, "Unexpected Char ({})", ch),
                LexError::InvalidNumber { .. } => write!(f, "Invalid Number"),
            },
            Error::ParseError(parse_error) => match parse_error{
                ParseError::End { .. } => write!(f, "Expected end of input"),
                ParseError::UnexpectedToken { expected, found, .. } 
                    => write!(f, "Unexpected Token: expected {}, found: {}", expected, found),
                ParseError::ExpectedExpression { found, .. } 
                    => write!(f,"Expected Expression, found:{}", found),
            },
            Error::RuntimeError(runtime_error) => match runtime_error {
                RuntimeError::DivideByZero { .. } => write!(f,"Divide by Zero"),
                RuntimeError::Overflow { .. } => write!(f,"Arithmetic Overflow"),
                RuntimeError::TypeMismatch { .. } => write!(f,"Type Mismatch"),
                RuntimeError::UndefinedOperator { .. } => write!(f,"Undefined Operator"),
            },
        }
    }
}