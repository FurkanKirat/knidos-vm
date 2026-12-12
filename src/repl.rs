use crate::{chunk::Value, compiler, error::Error, lexer, parser, vm};

pub fn run(input: &str) -> Result<Value, Error>{
    let lexed = lexer::tokenize(input)?;
    let parsed = parser::parse(lexed)?;
    let compiled = compiler::compile(&parsed);
    let executed = vm::execute(compiled)?;
    Ok(executed)
}