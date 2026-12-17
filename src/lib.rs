pub mod error;
pub mod repl;

mod lexer;
mod parser;
mod compiler;
mod vm;
mod span;

#[cfg(test)]
mod tests;
