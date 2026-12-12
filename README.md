# Knidos VM

A small bytecode virtual machine written in Rust: a hand-written lexer, a Pratt parser, a compiler to stack bytecode and a stack-based VM, behind an interactive REPL.

Right now Knidos evaluates arithmetic expressions. The plan is to grow it into a small language over time (see [FUTURE.md](docs/FUTURE.md)).

> **About the name:** Knidos was an ancient city at the tip of the Datça peninsula. It started on the mainland and grew out into the sea, which is the plan for this project too. It was also home to Eudoxus of Knidos, one of antiquity's greatest mathematicians, and to Sostratus, the architect credited with the Lighthouse of Alexandria.

## Example

The REPL reads one expression per line and prints the result. When there is an error, it marks the location under your input:

```
2 + 3 * 4
14
(2 + 3) * 4
20
7 / 2
3
7.0 / 2
3.5
-(4 - 10)
6
1 / (2 - 2)
^^^^^^^^^^
Error: Divide by Zero
(1 + 2
      ^
Error: Unexpected Token: expected ), found: end of input
9223372036854775807 + 1
^^^^^^^^^^^^^^^^^^^^^^^
Error: Arithmetic Overflow
```

## Features

- Integers (`i64`) and floats (`f64`), with `+ - * /`, unary `+`/`-` and parentheses
- Correct precedence and left associativity (Pratt parsing)
- Mixed int/float arithmetic promotes to float. Integer division truncates toward zero (`-7 / 2 = -3`)
- Checked arithmetic: integer overflow, division by zero and non-finite float results are runtime errors, never silent wrap-around or `inf`
- Every token, AST node and bytecode instruction carries a source span, so lex, parse and runtime errors all point at the exact place in the input

## How it works

An expression passes through four stages. Each stage has a clear input and output, and its own error type:

```
source ──▶ Lexer ──▶ tokens ──▶ Parser ──▶ AST ──▶ Compiler ──▶ bytecode ──▶ VM ──▶ value
```

The expression `1 + 2 * 3` goes through the stages like this:

| Stage | Output |
| :--- | :--- |
| Lexer | `1` `+` `2` `*` `3` `Eof` |
| Parser | `Add(1,Mul(2,3))` |
| Compiler | `CONST(1); CONST(2); CONST(3); MUL; ADD;` |
| VM | `7` |

- **Lexer:** Turns characters into tokens and rejects malformed numbers and unknown characters.
- **Parser:** A Pratt parser that builds the AST. Precedence and associativity come from per-operator binding powers. Whether a `-` is unary or binary depends on where the parser meets it.
- **Compiler:** Walks the AST in post-order and emits stack instructions. Literals go into a constant pool.
- **VM:** A fetch-dispatch loop over the instructions with a value stack.

The reasoning behind the main choices is in [DESIGN.md](docs/DESIGN.md).

## Running

```sh
cargo run      # start the REPL
cargo test     # run the test suites
```

To exit the REPL, close stdin: `Ctrl+D` on Linux/macOS, or `Ctrl+Z` then `Enter` on Windows.

## Project layout

```
src/
├── main.rs       REPL loop and error display
├── repl.rs       run(): chains the four stages
├── token.rs      tokens and spans
├── lexer.rs      source → tokens
├── expr.rs       AST and operator binding powers
├── parser.rs     tokens → AST (Pratt parser)
├── chunk.rs      bytecode, constant pool, values
├── compiler.rs   AST → bytecode
├── vm.rs         bytecode → value
├── error.rs      per-stage error types and the unified Error
└── tests/        test suite for each stage
```

## Tests

The lexer, parser, compiler and VM each have their own test suite. Parser and compiler tests compare a span-free text form of the output (`Add(1,Mul(2,3))`, `CONST(1); CONST(2); ADD;`), so they check structure without depending on exact source positions. Span behaviour is covered by dedicated tests.

## Documentation

- [DESIGN.md](docs/DESIGN.md): design decisions and the reasons behind them
- [FUTURE.md](docs/FUTURE.md): planned features (variables, control flow, byte-encoded instructions)
- [KNOWN-ISSUES.md](docs/KNOWN-ISSUES.md): current limitations

## Why

This is a learning project for Rust and for how language implementations work from the inside. All code in this repository is written by hand.
