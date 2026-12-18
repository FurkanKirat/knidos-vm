use crate::{tests::compiler::test_helper};


#[test]
fn constant_test(){
    let input = "3";
    let display= "CONST(3);";
    assert_eq!(display, test_helper::process(input));
}

#[test]
fn add_test(){
    let input = "2+3";
    let display= "CONST(2); CONST(3); ADD;";
    assert_eq!(display, test_helper::process(input));
}

#[test]
fn sub_test(){
    let input = "2-3";
    let display= "CONST(2); CONST(3); SUB;";
    assert_eq!(display, test_helper::process(input));
}

#[test]
fn mul_test(){
    let input = "2*3";
    let display= "CONST(2); CONST(3); MUL;";
    assert_eq!(display, test_helper::process(input));
}

#[test]
fn div_test(){
    let input = "2/3";
    let display= "CONST(2); CONST(3); DIV;";
    assert_eq!(display, test_helper::process(input));
}

#[test]
fn float_test(){
    let input = "2.1*3.1";
    let display= "CONST(2.1); CONST(3.1); MUL;";
    assert_eq!(display, test_helper::process(input));
}

#[test]
fn integer_float_test(){
    let input = "2.0*3";
    let display= "CONST(2.0); CONST(3); MUL;";
    assert_eq!(display, test_helper::process(input));
}

#[test]
fn double_multiply_test(){
    let input = "2*3*5";
    let display= "CONST(2); CONST(3); MUL; CONST(5); MUL;";
    assert_eq!(display, test_helper::process(input));
}


#[test]
fn order_of_operations_test(){
    let input = "2+3*5";
    let display= "CONST(2); CONST(3); CONST(5); MUL; ADD;";
    assert_eq!(display, test_helper::process(input));
}

#[test]
fn paranthesis_test(){
    let input = "(2+3)*5";
    let display= "CONST(2); CONST(3); ADD; CONST(5); MUL;";
    assert_eq!(display, test_helper::process(input));
}

#[test]
fn double_paranthesis_test(){
    let input = "(2*(5+3))*5";
    let display= "CONST(2); CONST(5); CONST(3); ADD; MUL; CONST(5); MUL;";
    assert_eq!(display, test_helper::process(input));
}

#[test]
fn all_test(){
    let input = "1-2*3+4/5";
    let display= "CONST(1); CONST(2); CONST(3); MUL; SUB; CONST(4); CONST(5); DIV; ADD;";
    assert_eq!(display, test_helper::process(input));
}


#[test]
fn unary_neg_test(){
    let input = "-5";
    let display= "CONST(5); NEG;";
    assert_eq!(display, test_helper::process(input));
}

#[test]
fn unary_pos_test(){
    let input = "+5";
    let display= "CONST(5);";
    assert_eq!(display, test_helper::process(input));
}


#[test]
fn unary_pos_test2(){
    let input = "+++++5";
    let display= "CONST(5);";
    assert_eq!(display, test_helper::process(input));
}

#[test]
fn double_unary_neg_test(){
    let input = "--5";
    let display= "CONST(5); NEG; NEG;";
    assert_eq!(display, test_helper::process(input));
}

#[test]
fn triple_unary_neg_test(){
    let input = "---5";
    let display= "CONST(5); NEG; NEG; NEG;";
    assert_eq!(display, test_helper::process(input));
}

#[test]
fn paranthesis_unary_test(){
    let input = "-(5-3)";
    let display= "CONST(5); CONST(3); SUB; NEG;";
    assert_eq!(display, test_helper::process(input));
}

#[test]
fn minus_minus_test(){
    let input = "-(-5-3)";
    let display= "CONST(5); NEG; CONST(3); SUB; NEG;";
    assert_eq!(display, test_helper::process(input));
}

#[test]
fn minus_mult_test(){
    let input = "-2 * 3";
    let display= "CONST(2); NEG; CONST(3); MUL;";
    assert_eq!(display, test_helper::process(input));
}

#[test]
fn minus_mult_test2(){
    let input = "2 *-3";
    let display= "CONST(2); CONST(3); NEG; MUL;";
    assert_eq!(display, test_helper::process(input));
}


#[test]
fn redundant_paranthesis_test(){
    let input = "((1))";
    let display= "CONST(1);";
    assert_eq!(display, test_helper::process(input));
}


#[test]
fn binary_and_unary_test(){
    let input = "2--3";
    let display= "CONST(2); CONST(3); NEG; SUB;";
    assert_eq!(display, test_helper::process(input));
}