use crate::lexer::{lexer, token::TokenKind};

#[test]
fn and_test(){
    let input = "true && false";
    let tokens = vec!(TokenKind::Bool(true), TokenKind::And, TokenKind::Bool(false));
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap());
}

#[test]
fn or_test(){
    let input = "true || false";
    let tokens = vec!(TokenKind::Bool(true), TokenKind::Or, TokenKind::Bool(false));
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap());
}

#[test]
fn xor_test(){
    let input = "true ^ false";
    let tokens = vec!(TokenKind::Bool(true), TokenKind::Xor, TokenKind::Bool(false));
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap());
}