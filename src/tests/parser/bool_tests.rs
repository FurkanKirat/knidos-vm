use crate::{tests::parser::test_helper};

#[test]
fn and_test(){
    let input = "true && false";
    let display= "And(true,false)";
    assert_eq!(display, test_helper::process(input).unwrap());
}

#[test]
fn or_test(){
    let input = "true || false";
    let display= "Or(true,false)";
    assert_eq!(display, test_helper::process(input).unwrap());
}

#[test]
fn xor_test(){
    let input = "true ^ false";
    let display= "Xor(true,false)";
    assert_eq!(display, test_helper::process(input).unwrap());
}