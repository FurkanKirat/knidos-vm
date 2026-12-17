pub mod error;
pub mod lexer;
pub mod parser;
pub mod compiler;
pub mod repl;
pub mod vm;
mod span;

#[cfg(test)]
mod tests;
