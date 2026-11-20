use crate::lexer;
use crate::token::{Span, TokenKind};
use crate::error::LexError;

#[test]
fn blank_test(){
    let input = "";
    let tokens: Vec<TokenKind> = vec!();
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap());
}

#[test]
fn space_test(){
    let input = " ";
    let tokens: Vec<TokenKind> = vec!();
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap());
}

#[test]
fn space_add_test1(){
    let input = "2 + 3";
    let tokens: Vec<TokenKind> = vec!(TokenKind::Integer(2), TokenKind::Plus, TokenKind::Integer(3));
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap());
}

#[test]
fn space_add_test2(){
    let input = "2+ 3";
    let tokens: Vec<TokenKind> = vec!(TokenKind::Integer(2), TokenKind::Plus, TokenKind::Integer(3));
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap());
}

#[test]
fn space_add_test3(){
    let input = "2 +3";
    let tokens: Vec<TokenKind> = vec!(TokenKind::Integer(2), TokenKind::Plus, TokenKind::Integer(3));
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap());
}

#[test]
fn two_plus_three_test(){
    let input = "2+3";
    let tokens = vec!(TokenKind::Integer(2), TokenKind::Plus, TokenKind::Integer(3));
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap());
}

#[test]
fn two_minus_three_test(){
    let input = "2-3";
    let tokens = vec!(TokenKind::Integer(2), TokenKind::Minus, TokenKind::Integer(3));
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap());
}

#[test]
fn two_star_three_test(){
    let input = "2*3";
    let tokens = vec!(TokenKind::Integer(2), TokenKind::Star, TokenKind::Integer(3));
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap());
}

#[test]
fn two_slash_three_test(){
    let input = "2/3";
    let tokens = vec!(TokenKind::Integer(2), TokenKind::Slash, TokenKind::Integer(3));
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap());
}


#[test]
fn twenty_plus_thirty_one_test(){
    let input = "24+31";
    let tokens = vec!(TokenKind::Integer(24), TokenKind::Plus, TokenKind::Integer(31));
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap());
}

// #[test]
// fn overflow_one_test(){
//     let input = "99999999999999999999+99999999999999999999";
//     let tokens = vec!(Token::Integer{val: 99999999999999999999}, Token::Plus, Token::Integer{val: 99999999999999999999});
//     assert_eq!(tokens, lexer::tokenize_kind(input).unwrap());
// }

#[test]
fn float_test(){
    let input = "2.1*3.1";
    let tokens = vec!(TokenKind::Float(2.1), TokenKind::Star, TokenKind::Float(3.1));
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap());
}

#[test]
fn float_zero_test(){
    let input = "0.5";
    let tokens = vec!(TokenKind::Float(0.5));
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap());
}

#[test]
fn float_whole_number_test(){
    let input = "1.2.3";
    let tokens = LexError::InvalidNumber {span: Span{start:0, end: 5}};
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap_err());
}

#[test]
fn float_double_dot_test(){
    let input = "2.0";
    let tokens = vec!(TokenKind::Float(2.0));
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap());
}



#[test]
fn float_starting_zero_test(){
    let input = "2.01*3.01";
    let tokens = vec!(TokenKind::Float(2.01), TokenKind::Star, TokenKind::Float(3.01));
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap());
}

#[test]
fn float_ending_zero_test(){
    let input = "2.1*3.010";
    let tokens = vec!(TokenKind::Float(2.1), TokenKind::Star, TokenKind::Float(3.01));
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap());
}
#[test]
fn float_starting_dot_test(){
    let input = ".01*3.01";
    let tokens = LexError::UnexpectedChar { ch: '.', index: 0 };
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap_err());
}

#[test]
fn dot_after_int_dot_test(){
    let input = "2.";
    let tokens = LexError::InvalidNumber { span: Span{start:0, end: 2} };
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap_err());
}

#[test]
fn unexpected_token_test(){
    let input = "2 $ 3";
    let tokens = LexError::UnexpectedChar {ch: '$', index: 2};
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap_err());
}

#[test]
fn overflow_integer_test(){
    let input = "99999999999999999999";
    let tokens =  LexError::InvalidNumber {span: Span{start:0, end: 20}};
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap_err());
}

#[test]
fn overflow_float_stress_test(){
    let input = "1797693134862315708145274237317043567980705675258449965989174768031572607800285387605895586327668781715404589535143824642343213268894641827684675467035375169860499105765512820762454900903893289440758685084551339423045832369032229481658085593321233482747978262041447231687381771809192998812504040261841248583680.1";
    let tokens =  LexError::InvalidNumber {span: Span{start:0, end: input.len()}};
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap_err());
}

#[test]
fn should_not_overflow_float_test1(){
    let input = "3.14159265358979323846";
    let tokens = vec!(TokenKind::Float(3.14159265358979323846));
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap());
}

#[test]
fn should_not_overflow_float_test2(){
    let input = "12345678901234567890.5";
    let tokens = vec!(TokenKind::Float(12345678901234567890.5));
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap());
}

#[test]
fn james_bond_test(){
    let input = "007";
    let tokens = vec!(TokenKind::Integer(7));
    assert_eq!(tokens, lexer::tokenize_kind(input).unwrap());
}









