use crate::tests::compiler::test_helper;

#[test]
fn and_test(){
    let input = "true && false";
    let display= "CONST(true); CONST(false); AND;";
    assert_eq!(display, test_helper::process(input));
}

#[test]
fn or_test(){
    let input = "true || false";
    let display= "CONST(true); CONST(false); OR;";
    assert_eq!(display, test_helper::process(input));
}

#[test]
fn xor_test(){
    let input = "true ^ false";
    let display= "CONST(true); CONST(false); XOR;";
    assert_eq!(display, test_helper::process(input));
}
