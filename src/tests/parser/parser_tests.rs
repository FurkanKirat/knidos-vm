use crate::{error::ParseError, lexer::token::TokenKind, span::Span, tests::parser::test_helper};

#[test]
fn blank_test(){
    let input = "";
    let err = test_helper::process(input).unwrap_err();
    assert_eq!(ParseError::ExpectedExpression { found: TokenKind::Eof, span: Span{start:0, end:0} }, err);
}

#[test]
fn pos3_test(){
    let input = "+ 3";
    let display= "Pos(3)";
    assert_eq!(display, test_helper::process(input).unwrap());

}

#[test]
fn two_plus_three_test(){
    let input = "2 + 3";
    let display= "Add(2,3)";
    assert_eq!(display, test_helper::process(input).unwrap());
}

#[test]
fn two_minus_three_test(){
    let input = "2-3";
    let display= "Sub(2,3)";
    assert_eq!(display, test_helper::process(input).unwrap());
}

#[test]
fn two_mul_three_test(){
    let input = "2*3";
    let display= "Mul(2,3)";
    assert_eq!(display, test_helper::process(input).unwrap());
}

#[test]
fn two_div_three_test(){
    let input = "2/3";
    let display= "Div(2,3)";
    assert_eq!(display, test_helper::process(input).unwrap());
}


#[test]
fn twenty_plus_thirty_one_test(){
    let input = "24+31";
    let display= "Add(24,31)";
    assert_eq!(display, test_helper::process(input).unwrap());
}

#[test]
fn float_test(){
    let input = "2.1*3.1";
    let display= "Mul(2.1,3.1)";
    assert_eq!(display, test_helper::process(input).unwrap());
}

#[test]
fn integer_float_test(){
    let input = "2.0*3";
    let display= "Mul(2.0,3)";
    assert_eq!(display, test_helper::process(input).unwrap());
}

#[test]
fn double_multiply_test(){
    let input = "2*3*5";
    let display= "Mul(Mul(2,3),5)";
    assert_eq!(display, test_helper::process(input).unwrap());
}

#[test]
fn order_of_operations_test(){
    let input = "2+3*5";
    let display= "Add(2,Mul(3,5))";
    assert_eq!(display, test_helper::process(input).unwrap());
}

#[test]
fn paranthesis_test(){
    let input = "(2+3)*5";
    let display= "Mul(Add(2,3),5)";
    assert_eq!(display, test_helper::process(input).unwrap());
}

#[test]
fn double_paranthesis_test(){
    let input = "(2*(5+3))*5";
    let display= "Mul(Mul(2,Add(5,3)),5)";
    assert_eq!(display, test_helper::process(input).unwrap());
}

#[test]
fn double_minus_test(){
    let input = "4-5-6";
    let display= "Sub(Sub(4,5),6)";
    assert_eq!(display, test_helper::process(input).unwrap());
}

#[test]
fn double_div_test(){
    let input = "4/5/6";
    let display= "Div(Div(4,5),6)";
    assert_eq!(display, test_helper::process(input).unwrap());
}

#[test]
fn add_minus_test(){
    let input = "4-5+6";
    let display= "Add(Sub(4,5),6)";
    assert_eq!(display, test_helper::process(input).unwrap());
}

#[test]
fn all_test(){
    let input = "1-2*3+4/5";
    let display= "Add(Sub(1,Mul(2,3)),Div(4,5))";
    assert_eq!(display, test_helper::process(input).unwrap());
}

#[test]
fn double_unary_test(){
    let input = "--5";
    let display= "Neg(Neg(5))";
    assert_eq!(display, test_helper::process(input).unwrap());
}

#[test]
fn triple_unary_test(){
    let input = "---5";
    let display= "Neg(Neg(Neg(5)))";
    assert_eq!(display, test_helper::process(input).unwrap());
}

#[test]
fn paranthesis_unary_test(){
    let input = "-(5-3)";
    let display= "Neg(Sub(5,3))";
    assert_eq!(display, test_helper::process(input).unwrap());
}

#[test]
fn minus_minus_test(){
    let input = "-(-5-3)";
    let display= "Neg(Sub(Neg(5),3))";
    assert_eq!(display, test_helper::process(input).unwrap());
}

#[test]
fn minus_mult_test(){
    let input = "-2 * 3";
    let display= "Mul(Neg(2),3)";
    assert_eq!(display, test_helper::process(input).unwrap());
}

#[test]
fn minus_mult_test2(){
    let input = "2 *-3";
    let display= "Mul(2,Neg(3))";
    assert_eq!(display, test_helper::process(input).unwrap());
}


#[test]
fn redundant_paranthesis_test(){
    let input = "((1))";
    let display= "1";
    assert_eq!(display, test_helper::process(input).unwrap());
}

#[test]
fn binary_and_unary_test(){
    let input = "2--3";
    let display= "Sub(2,Neg(3))";
    assert_eq!(display, test_helper::process(input).unwrap());
}



#[test]
fn lonely_left_paranthesis_test(){
    let input = "(2-3";
    assert_eq!(ParseError::UnexpectedToken { expected: TokenKind::RParen, found: TokenKind::Eof, span: Span { start: 4, end: 4 } }, test_helper::process(input).unwrap_err());
}

#[test]
fn lonely_right_paranthesis_test(){
    let input = "2-3)";
    assert_eq!(ParseError::End { span: Span { start: 3, end: 4 } } , test_helper::process(input).unwrap_err());
}


#[test]
fn empty_left_test(){
    let input = "*2";
    assert_eq!(ParseError::ExpectedExpression { found: TokenKind::Star, span: Span { start: 0, end: 1 } } , test_helper::process(input).unwrap_err());
}

#[test]
fn empty_right_test(){
    let input = "2*";
    assert_eq!(ParseError::ExpectedExpression { found: TokenKind::Eof, span: Span { start: 2, end: 2 } } , test_helper::process(input).unwrap_err());
}

#[test]
fn just_paranthesis_test(){
    let input = "()";
    assert_eq!(ParseError::ExpectedExpression { found: TokenKind::RParen, span: Span { start: 1, end: 2 } } , test_helper::process(input).unwrap_err());
}

#[test]
fn just_integers_test(){
    let input = "2 3";
    assert_eq!(ParseError::End { span: Span { start: 2, end: 3 } } , test_helper::process(input).unwrap_err());
}