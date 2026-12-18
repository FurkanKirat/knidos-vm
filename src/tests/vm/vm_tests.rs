use crate::{compiler::{chunk::Value, compiler}, error::RuntimeError, lexer::lexer, parser::parser, span::Span, vm::vm};


#[test]
fn constant_test(){
    let input = "3";
    let display= Value::Int(3);
    assert_eq!(display, process(input).unwrap());
}

#[test]
fn add_test(){
    let input = "2+3";
    let display= Value::Int(5);
    assert_eq!(display, process(input).unwrap());
}

#[test]
fn pos_sub_test(){
    let input = "3-2";
    let display= Value::Int(1);
    assert_eq!(display, process(input).unwrap());
}

#[test]
fn neg_sub_test(){
    let input = "2-3";
    let display= Value::Int(-1);
    assert_eq!(display, process(input).unwrap());
}

#[test]
fn mul_test(){
    let input = "2*3";
    let display= Value::Int(6);
    assert_eq!(display, process(input).unwrap());
}

#[test]
fn div_test(){
    let input = "2/3";
    let display= Value::Int(0);
    assert_eq!(display, process(input).unwrap());
}

#[test]
fn twenty_plus_thirty_one_test(){
    let input = "24+31";
    let display= Value::Int(55);
    assert_eq!(display, process(input).unwrap());
}


#[test]
fn float_add_test(){
    let input = "1.9+3.1";
    let display= Value::Float(5.0);
    assert_eq!(display, process(input).unwrap());
}

#[test]
fn float_sub_test(){
    let input = "5.2-1.6";
    let display= Value::Float(5.2 - 1.6);
    assert_eq!(display, process(input).unwrap());
}

#[test]
fn float_mul_test(){
    let input = "2.1*3.1";
    let display= Value::Float(2.1 * 3.1);
    assert_eq!(display, process(input).unwrap());
}

#[test]
fn float_div_test(){
    let input = "1.6/5.3";
    let display= Value::Float(1.6/5.3);
    assert_eq!(display, process(input).unwrap());
}

#[test]
fn integer_float_mul_test(){
    let input = "2.0*3";
    let display= Value::Float(6.0);
    assert_eq!(display, process(input).unwrap());
}

#[test]
fn integer_float_div_test(){
    let input = "2.0/3";
    let display= Value::Float(2.0/3.0);
    assert_eq!(display, process(input).unwrap());
}

#[test]
fn integer_float_add_test(){
    let input = "2.0+3";
    let display= Value::Float(5.0);
    assert_eq!(display, process(input).unwrap());
}

#[test]
fn integer_float_add_test2(){
    let input = "2.1+3";
    let display= Value::Float(5.1);
    assert_eq!(display, process(input).unwrap());
}

#[test]
fn integer_float_sub_test2(){
    let input = "2.1-3";
    let display= Value::Float(2.1-3.0);
    assert_eq!(display, process(input).unwrap());
}

#[test]
fn double_multiply_test(){
    let input = "2*3*5";
    let display= Value::Int(30);
    assert_eq!(display, process(input).unwrap());
}

#[test]
fn order_of_operations_test(){
    let input = "2+3*5";
    let display= Value::Int(17);
    assert_eq!(display, process(input).unwrap());
}

#[test]
fn paranthesis_test(){
    let input = "(2+3)*5";
    let display= Value::Int(25);
    assert_eq!(display, process(input).unwrap());
}

#[test]
fn double_paranthesis_test(){
    let input = "(2*(5+3))*5";
    let display= Value::Int(80);
    assert_eq!(display, process(input).unwrap());
}

#[test]
fn double_minus_test(){
    let input = "4-5-6";
    let display= Value::Int(-7);
    assert_eq!(display, process(input).unwrap());
}

#[test]
fn double_div_test(){
    let input = "4/5/6";
    let display= Value::Int(0);
    assert_eq!(display, process(input).unwrap());
}

#[test]
fn add_minus_test(){
    let input = "4-5+6";
    let display= Value::Int(5);
    assert_eq!(display, process(input).unwrap());
}

#[test]
fn all_test(){
    let input = "1-2*3+4/5";
    let display= Value::Int(-5);
    assert_eq!(display, process(input).unwrap());
}

#[test]
fn double_unary_test(){
    let input = "--5";
    let display= Value::Int(5);
    assert_eq!(display, process(input).unwrap());
}

#[test]
fn triple_unary_test(){
    let input = "---5";
    let display= Value::Int(-5);
    assert_eq!(display, process(input).unwrap());
}

#[test]
fn paranthesis_unary_test(){
    let input = "-(5-3)";
    let display= Value::Int(-2);
    assert_eq!(display, process(input).unwrap());
}

#[test]
fn minus_minus_test(){
    let input = "-(-5-3)";
    let display= Value::Int(8);
    assert_eq!(display, process(input).unwrap());
}

#[test]
fn minus_mult_test(){
    let input = "-2 * 3";
    let display= Value::Int(-6);
    assert_eq!(display, process(input).unwrap());
}

#[test]
fn minus_mult_test2(){
    let input = "2 *-3";
    let display= Value::Int(-6);
    assert_eq!(display, process(input).unwrap());
}

#[test]
fn redundant_paranthesis_test(){
    let input = "((1))";
    let display= Value::Int(1);
    assert_eq!(display, process(input).unwrap());
}

#[test]
fn binary_and_unary_test(){
    let input = "2--3";
    let display= Value::Int(5);
    assert_eq!(display, process(input).unwrap());
}


#[test]
fn does_not_overflow_int_test(){
    let input = format!("{}+{}", i64::MAX, 0);
    let display= Value::Int(i64::MAX);
    assert_eq!(display, process(&input).unwrap());
}

#[test]
fn does_not_underflow_int_test(){
    let input = format!("{}-{}+{}", i64::MIN + 1, 1, 0);
    let display= Value::Int(i64::MIN);
    assert_eq!(display, process(&input).unwrap());
}



#[test]
fn int_max_negative_test(){
    let input = format!("-{}", i64::MAX);
    let display= Value::Int(i64::MIN + 1);
    assert_eq!(display, process(&input).unwrap());
}

#[test]
fn double_divide_test(){
    let input = "8/2/2";
    let display= Value::Int(2);
    assert_eq!(display, process(&input).unwrap());
}

#[test]
fn integer_division_test(){
    let input = "5/2";
    let display= Value::Int(2);
    assert_eq!(display, process(&input).unwrap());
}


#[test]
fn neg_integer_division_test(){
    let input = "-5/2";
    let display= Value::Int(-2);
    assert_eq!(display, process(&input).unwrap());
}

#[test]
fn float_overflow_inf_test(){
    let input = format!("{:.1}*10", f64::MAX);
    let output = process(&input).unwrap_err();
    assert!(matches!(output, RuntimeError::Overflow{..}));
}

#[test]
fn divide_by_zero_test(){
    let input = "2/0";
    let output = process(&input).unwrap_err();
    assert!(matches!(output, RuntimeError::DivideByZero{..}));
}

#[test]
fn divide_by_zero_float_test(){
    let input = "2.0/0.0";
    let output = process(&input).unwrap_err();
    assert!(matches!(output, RuntimeError::DivideByZero{..}));
}

#[test]
fn overflow_int_test(){
    let input = format!("{}+{}", i64::MAX, 1);
    let output = process(&input).unwrap_err();
    assert!(matches!(output, RuntimeError::Overflow{..}));
}

#[test]
fn underflow_int_test(){
    let input = format!("{}-{}-{}", i64::MIN + 1, 1, 1);
    let output = process(&input).unwrap_err();
    assert!(matches!(output, RuntimeError::Overflow{..}));
}

#[test]
fn span_test(){
    let input = "3/(2-2)";
    let display= RuntimeError::DivideByZero { span: Span {start:0, end:6} };
    assert_eq!(display, process(&input).unwrap_err());
}

#[test]
fn neg_int_min_to_max_test(){
    let input = format!("({}-{})/{}", i64::MIN + 1, 1, -1);
     let output = process(&input).unwrap_err();
    assert!(matches!(output, RuntimeError::Overflow{..}));
}

#[test]
fn neg_int_min_to_max_test2(){
    let input = format!("-({}-{})", i64::MIN + 1, 1);
     let output = process(&input).unwrap_err();
    assert!(matches!(output, RuntimeError::Overflow{..}));
}

#[test]
fn true_equals_true_test(){
    let input = "true == true";
    let display= Value::Bool(true);
    assert_eq!(display, process(&input).unwrap());
}

#[test]
fn false_equals_false_test(){
    let input = "false == false";
    let display= Value::Bool(true);
    assert_eq!(display, process(&input).unwrap());
}

#[test]
fn not_false_equals_true_test(){
    let input = "!true == false";
    let display= Value::Bool(true);
    assert_eq!(display, process(&input).unwrap());
}

#[test]
fn false_not_equals_true_test(){
    let input = "true != false";
    let display= Value::Bool(true);
    assert_eq!(display, process(&input).unwrap());
}

#[test]
fn float_equals_int_test(){
    let input = "1.0 == 1";
    let display= Value::Bool(true);
    assert_eq!(display, process(&input).unwrap());
}

#[test]
fn less_test(){
    let input = "1 < 2";
    let display= Value::Bool(true);
    assert_eq!(display, process(&input).unwrap());
}

#[test]
fn greater_test(){
    let input = "1 > 2";
    let display= Value::Bool(false);
    assert_eq!(display, process(&input).unwrap());
}

#[test]
fn greater_eq_test(){
    let input = "1 >= 2";
    let display= Value::Bool(false);
    assert_eq!(display, process(&input).unwrap());
}
#[test]
fn greater_eq_test2(){
    let input = "2 >= 2";
    let display= Value::Bool(true);
    assert_eq!(display, process(&input).unwrap());
}

#[test]
fn bool_comparison_test(){
    let input = "true > false";
    let output = process(&input).unwrap_err();
    assert!(matches!(output, RuntimeError::UndefinedOperator{..}));
}

#[test]
fn bool_int_equality_test(){
    let input = "true == 1";
    let output = process(&input).unwrap_err();
    assert!(matches!(output, RuntimeError::UndefinedOperator{..}));
}

#[test]
fn not_int_test(){
    let input = "!1";
    let output = process(&input).unwrap_err();
    assert!(matches!(output, RuntimeError::UndefinedOperator{..}));
}

#[test]
fn neg_bool_test(){
    let input = "-true";
    let output = process(&input).unwrap_err();
    assert!(matches!(output, RuntimeError::UndefinedOperator{..}));
}

#[test]
fn int_float_comparison_test(){
    let input = "1 < 2.5";
    let display = Value::Bool(true);
    assert_eq!(display, process(&input).unwrap());
}

#[test]
fn arithmetic_comparison_test(){
    let input = "1 + 2 < 4";
    let display = Value::Bool(true);
    assert_eq!(display, process(&input).unwrap());
}

#[test]
fn eq_comp_order_test(){
    let input = "1 < 2 == true";
    let display = Value::Bool(true);
    assert_eq!(display, process(&input).unwrap());
}

#[test]
fn not_comp_order_test(){
    let input = "!1 < 2";
    let output = process(&input).unwrap_err();
    assert!(matches!(output, RuntimeError::UndefinedOperator { .. }));
}

fn process(input: &str) -> Result<Value, RuntimeError>{
    let lexed = lexer::tokenize(input).unwrap();
    let parsed = parser::parse(lexed).unwrap();
    let compiled = compiler::compile(&parsed);
    vm::execute(compiled)
}