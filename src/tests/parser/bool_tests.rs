use crate::{error::ParseError, lexer::lexer, parser::parser};

#[test]
fn and_test(){
    let input = "true && false";
    let display= "And(true,false)";
    assert_eq!(display, process(input).unwrap());
}

#[test]
fn or_test(){
    let input = "true || false";
    let display= "Or(true,false)";
    assert_eq!(display, process(input).unwrap());
}

#[test]
fn xor_test(){
    let input = "true ^ false";
    let display= "Xor(true,false)";
    assert_eq!(display, process(input).unwrap());
}

fn process(input: &str) -> Result<String, ParseError>{
    let lexed = lexer::tokenize(input).unwrap();
    let parsed = parser::parse(lexed);
    parsed.map(|expr| expr.to_string())
}