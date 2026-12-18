use crate::{compiler::compiler, lexer::lexer, parser::parser};

pub fn process(input: &str) -> String{
    let lexed = lexer::tokenize(input).unwrap();
    let parsed = parser::parse(lexed).unwrap();
    let compiled = compiler::compile(&parsed);
    compiled.to_string()
}