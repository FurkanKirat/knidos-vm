use crate::{error::ParseError, lexer::lexer, parser::parser};

pub fn process(input: &str) -> Result<String, ParseError>{
    let lexed = lexer::tokenize(input).unwrap();
    let parsed = parser::parse(lexed);
    parsed.map(|expr| expr.to_string())
}