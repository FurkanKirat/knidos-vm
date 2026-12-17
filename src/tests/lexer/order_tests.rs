use crate::lexer::{lexer, token::TokenKind};

#[test]
fn equals_test(){
    let input = "==";
    let tokens = vec!(TokenKind::Equals);
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap());
}

#[test]
fn assignment_test(){
    let input = "=";
    let tokens = vec!(TokenKind::Assignment);
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap());
}

#[test]
fn greater_equals_test(){
    let input = ">=";
    let tokens = vec!(TokenKind::GreaterEq);
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap());
}

#[test]
fn less_equals_test(){
    let input = "<=";
    let tokens = vec!(TokenKind::LessEq);
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap());
}

#[test]
fn greater_test(){
    let input = ">";
    let tokens = vec!(TokenKind::Greater);
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap());
}

#[test]
fn less_test(){
    let input = "<";
    let tokens = vec!(TokenKind::Less);
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap());
}

#[test]
fn not_equals_test(){
    let input = "!=";
    let tokens = vec!(TokenKind::NotEq);
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap());
}

#[test]
fn not_test(){
    let input = "!";
    let tokens = vec!(TokenKind::Not);
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap());
}

#[test]
fn equals_assignment_test(){
    let input = "===";
    let tokens = vec!(TokenKind::Equals, TokenKind::Assignment);
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap());
}

#[test]
fn bigger_identifier_test(){
    let input = "a>=b";
    let tokens = vec!(TokenKind::Identifier("a".to_string()), TokenKind::GreaterEq, TokenKind::Identifier("b".to_string()));
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap());
}

#[test]
fn not_equal_identifier_test(){
    let input = "x!=0";
    let tokens = vec!(TokenKind::Identifier("x".to_string()), TokenKind::NotEq, TokenKind::Integer(0));
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap());
}

#[test]
fn not_identifier_test(){
    let input = "!x";
    let tokens = vec!(TokenKind::Not, TokenKind::Identifier("x".to_string()));
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap());
}

#[test]
fn assignment_blank_assignment_test(){
    let input = "= =";
    let tokens = vec!(TokenKind::Assignment, TokenKind::Assignment);
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap());
}

#[test]
fn greater_blank_assignment_test(){
    let input = "> =";
    let tokens = vec!(TokenKind::Greater, TokenKind::Assignment);
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap());
}

#[test]
fn less_blank_assignment_test(){
    let input = "< =";
    let tokens = vec!(TokenKind::Less, TokenKind::Assignment);
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap());
}

#[test]
fn identifier_assignment_test(){
    let input = "x = 1";
    let tokens = vec!(TokenKind::Identifier("x".to_string()), TokenKind::Assignment, TokenKind::Integer(1));
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap());
}










