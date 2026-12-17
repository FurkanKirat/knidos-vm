use crate::lexer::{lexer, token::{Keyword, TokenKind}};

#[test]
fn single_char_test(){
    let input = "A";
    let tokens: Vec<TokenKind> = vec!(TokenKind::Identifier("A".to_string()));
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap());
}

#[test]
fn two_chars_test(){
    let input = "AB";
    let tokens: Vec<TokenKind> = vec!(TokenKind::Identifier("AB".to_string()));
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap());
}

#[test]
fn string_operator_num_test(){
    let input = "AB + 3";
    let tokens: Vec<TokenKind> = vec!(TokenKind::Identifier("AB".to_string()), TokenKind::Plus, TokenKind::Integer(3));
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap());
}

#[test]
fn string_operator_keyword_test(){
    let input = "let x = 5";
    let tokens: Vec<TokenKind> = vec!(TokenKind::Keyword(Keyword::Let), TokenKind::Identifier("x".to_string()), TokenKind::Assignment, TokenKind::Integer(5));
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap());
}