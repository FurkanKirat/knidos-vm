# Design Decisions

## Lexer

### Number parsing: Rust's built-in `parse`
- **Decision:** Find the literal's full extent first, then convert the slice with `str::parse::<i64>()` / `parse::<f64>()`.
- **Why:** More accurate and simpler than accumulating digits by hand. The initial approach (separate `i64` accumulators for the integer and decimal parts) failed several tests (e.g. `2.05` lost its leading zero, long valid floats overflowed).
- **Consequences:**
  - `parse` follows Rust's rules rather than custom rules, so edge cases are checked explicitly: a trailing dot (`2.`) is rejected.
  - Non-finite results are rejected with `is_finite()` (`parse::<f64>` returns `inf` instead of an error on overflow).
  - Integers that don't fit in `i64` are rejected with `InvalidNumber`.

### Errors
- **Decision:** `tokenize` returns `Result<Vec<Token>, LexError>`; no `Invalid` token variant.
- **Why:** Errors are reported at the earliest point with their location instead of travelling to the parser as data.
- **Consequences:** Errors carry a byte `Span`/index into the source; line and column numbers are computed lazily when printing.

### Whitespace
- **Decision:** Whitespace separates tokens and never produces a token (`let x` stays two words, `2 3` is two numbers).

### Accepted / rejected inputs
- **Rejected:** `2.`, `.5`, `1.2.3`, unknown characters, overflowing numbers.
- **Accepted:** Leading zeros (`007` → `Integer(7)`).

### `Eof` token
- **Decision:** Append an `Eof` token at the end of the token stream.
- **Why:** The parser can always `peek` a token without `Option` handling in every grammar function, making end-of-input predictable. It also catches incomplete input (`2+`: "expected a number, found end of input") and leftover tokens (`2 3`, `2 + 3 )`: after parsing an expression the parser must sit at `Eof`).
- **Where it is added:** Lexer

## Arithmetic

### Division by zero (floats & integers)
- **Decision:** Dividing by zero (e.g. `3 / 0` or `3.0 / 0.0`) raises a runtime error/exception instead of returning `inf` or `NaN`.
- **Why:** Prevents silent `infinity` propagation risks; later this may be wrapped in a `Result`-like error model.

### Integer division
- **Decision:** `11 / 3` evaluates to `3` (truncating integer division).
- **Why:** Operations on two integers preserve the integer type rather than implicitly coercing to float.

### Integer overflow
- **Decision:** Use Rust's `checked_add` (and checked arithmetic equivalents) for integer operations (e.g. `INT_MAX + 1`).
- **Why:** Prevents silent wrap-around in release builds and panics in debug builds by turning overflows into controlled runtime errors.

## Bytecode & VM (v1)

### Unary plus (`+`)
- **Decision:** No dedicated `OpCode` for unary plus.
- **Why:** It acts as a no-op on numeric values, so the compiler/parser omits emitting an instruction for it.

### Instruction representation
- **Decision:** Represent bytecode instructions as Rust `enum` variants rather than raw `Vec<u8>` byte arrays for v1.
- **Why:** Enables fast prototyping, exhaustive pattern matching, and easier debugging before optimizing for memory layout.