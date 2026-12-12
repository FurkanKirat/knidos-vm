# Design Decisions

## Lexer

### Number parsing: Rust's built-in `parse`
- **Decision:** Find the literal's full extent first, then convert the slice with `str::parse::<i64>()` / `parse::<f64>()`.
- **Why:** More accurate and simpler than accumulating digits by hand. The initial approach (separate `i64` accumulators for the integer and decimal parts) failed several tests (e.g. `2.05` lost its leading zero, long valid floats overflowed).
- **Consequences:**
  - `parse` follows Rust's rules rather than custom rules, so edge cases are checked explicitly: a trailing dot (`2.`) is rejected.
  - Non-finite results are rejected with `is_finite()` (`parse::<f64>` returns `inf` instead of an error on overflow).
  - Integers that don't fit in `i64` are rejected with `InvalidNumber`.

### No negative literals
- **Decision:** `-` is always its own token. The parser decides whether it is unary or binary.
- **Consequences:** `i64::MIN` cannot be written as a single literal (see [KNOWN-ISSUES.md](KNOWN-ISSUES.md)).

### Errors
- **Decision:** `tokenize` returns `Result<Vec<Token>, LexError>`; no `Invalid` token variant.
- **Why:** Errors are reported at the earliest point with their location instead of travelling to the parser as data.
- **Consequences:** Errors carry a byte `Span`/index into the source, which the REPL turns into an underline.

### Whitespace
- **Decision:** Whitespace separates tokens and never produces a token (`let x` stays two words, `2 3` is two numbers).

### Accepted / rejected inputs
- **Rejected:** `2.`, `.5`, `1.2.3`, unknown characters, overflowing numbers.
- **Accepted:** Leading zeros (`007` → `Integer(7)`).

### `Eof` token
- **Decision:** Append an `Eof` token at the end of the token stream.
- **Why:** The parser can always `peek` a token without `Option` handling in every grammar function, making end-of-input predictable. It also catches incomplete input (`2+`: expected an expression, found end of input) and leftover tokens (`2 3`, `2 + 3 )`: after parsing an expression the parser must sit at `Eof`).
- **Where it is added:** Lexer

## Parser

### Pratt parsing with binding powers
- **Decision:** A single recursive `parse_expr(min_bp)` with a prefix part and an infix loop, instead of one function per precedence level.
- **Why:** Precedence and associativity become data (a binding-power table on the operator enums) rather than grammar structure. Adding an operator means adding a table entry.
- **Binding powers:**

  | Operator | Left | Right |
  | :--- | :--- | :--- |
  | `+` `-` | 1 | 2 |
  | `*` `/` | 3 | 4 |
  | unary `+` `-` | — | 5 |

- **Consequences:**
  - Left associativity comes from right power > left power (`2 - 3 - 4` → `Sub(Sub(2,3),4)`).
  - The infix loop never consumes a token it rejects. A weaker operator is left for an outer call.

### Unary vs. binary is decided by position
- **Decision:** A `+`/`-` seen in the prefix part (no left operand yet) is unary. Seen in the infix loop, it is binary.
- **Why:** No lookbehind or lexer context is needed (`2--3` → `Sub(2,Neg(3))`).

### End-of-input check lives in `parse`, not `parse_expr`
- **Decision:** `parse_expr` stops at any token it cannot continue with and never errors on it. The public `parse` checks that the next token is `Eof` afterwards.
- **Why:** Inner calls legitimately stop at `)` or a weaker operator. Only the outermost level knows that leftover input is an error.

### Empty input is a parse error
- **Decision:** An empty token stream (only `Eof`) is `ExpectedExpression`, and there is no "empty expression" AST node.
- **Why:** A valueless expression would have to be special-cased in every later stage. Skipping blank lines is the REPL's job.

### Parenthesized expressions take the inner expression's span
- **Decision:** `( e )` returns `e` as-is; there is no grouping node.
- **Consequences:** Error underlines stop before the closing `)` (see [KNOWN-ISSUES.md](KNOWN-ISSUES.md)).

## AST

### Every node carries a span
- **Decision:** `Expr` is `{ kind, span }`. Binary spans run from the left operand's start to the right operand's end. Unary spans run from the operator to the operand's end.

### Span-free text form for tests
- **Decision:** `Display` for `Expr` prints structure only (`Add(1,Mul(2,3))`, `Neg(5)`). Floats print with `{:?}` so `2.0` and `2` stay distinct.
- **Why:** `PartialEq` on `Expr` includes spans, so comparing hand-built trees would require writing every span by hand. Span behaviour is tested separately.

## Arithmetic

### Mixed int/float operations
- **Decision:** Int with int stays int. Any operation involving a float promotes both operands to float.

### Integer division
- **Decision:** `11 / 3` evaluates to `3`. Division truncates toward zero, so `-7 / 2` is `-3` (Rust semantics, not floor division).
- **Why:** Operations on two integers preserve the integer type rather than implicitly coercing to float.

### Division by zero (floats & integers)
- **Decision:** Dividing by zero (e.g. `3 / 0` or `3.0 / 0.0`) returns `RuntimeError::DivideByZero` instead of producing `inf` or `NaN`.
- **Why:** Prevents silent infinity propagation. Integer division by zero would otherwise panic even in release builds.
- **Consequences:** The zero check runs before `checked_div`. Any `None` from `checked_div` afterwards means overflow (`i64::MIN / -1`).

### Integer overflow
- **Decision:** Use checked arithmetic for all integer operations: `checked_add`, `checked_sub`, `checked_mul`, `checked_div`, `checked_neg`. A `None` becomes `RuntimeError::Overflow`.
- **Why:** Prevents silent wrap-around in release builds and panics in debug builds.

### Non-finite float results
- **Decision:** Any float operation whose result is not finite (e.g. `f64::MAX * 10`) returns `RuntimeError::Overflow`.
- **Why:** Consistent with the division-by-zero decision: no `inf` or `NaN` value ever reaches the stack.

## Bytecode & Compiler (v1)

### Instruction representation
- **Decision:** Represent bytecode instructions as Rust `enum` variants rather than raw `Vec<u8>` byte arrays for v1.
- **Why:** Enables fast prototyping, exhaustive pattern matching, and easier debugging before optimizing for memory layout.

### Chunk layout
- **Decision:** A `Chunk` holds three vectors: instructions, a constant pool, and a span per instruction (parallel to the instructions).
- **Why:** The span vector lets runtime errors point back at the source, like a line table in larger VMs.
- **Consequences:** Fields are private. Instructions are only added through `add_op(op, span)` and `add_constant(value, span)`, so an instruction can never be added without its span.

### Post-order compilation
- **Decision:** For each node, compile the operands first (left before right), then emit the operator.
- **Why:** This order leaves both operands on top of the stack when the operator runs. Left before right matters for `Sub` and `Div`.

### Unary plus (`+`)
- **Decision:** No dedicated `OpCode` for unary plus.
- **Why:** It is a no-op on numeric values, so the compiler emits only its operand's instructions.

### Constants are not deduplicated
- **Decision:** Every literal gets its own constant pool entry (`1 + 1` adds `1` twice).
- **Why:** The gain is negligible at REPL scale and indices are `usize`, so the pool has no size limit. Deduplication is in [FUTURE.md](FUTURE.md).

## VM

### Fetch, advance, dispatch
- **Decision:** Each iteration fetches the instruction at the current index, then dispatches on it. The loop ends when the index passes the last instruction.
- **Why:** Simple to follow, and it extends naturally to jumps, which will just set the index.

### Operand order
- **Decision:** Binary instructions pop the right operand first, then the left, and compute `left op right`.

### Stack invariants are compiler bugs, not user errors
- **Decision:** Stack underflow panics with `expect("stack underflow")`. A non-empty stack after the final value is popped is caught with `debug_assert!`.
- **Why:** Correctly compiled bytecode cannot trigger either. If one happens, the compiler is wrong, and that is not something the user should see as a normal error.

### Runtime errors carry the instruction's span
- **Decision:** The arithmetic helpers take the current instruction's span and attach it to `DivideByZero` / `Overflow`.

## Errors & REPL

### One error type per stage, unified at the top
- **Decision:** `LexError`, `ParseError` and `RuntimeError` stay separate. `Error` wraps all three, with a `From` impl for each, so `run` chains the stages with `?`.
- **Consequences:** `Error::span()` extracts the location from any stage. `Display` produces the message.

### REPL behaviour
- **Decision:**
  - Trailing whitespace and the line ending (`\n` / `\r\n`) are trimmed before evaluation. Leading whitespace is kept so spans stay aligned with what was typed.
  - Blank lines are skipped without evaluation.
  - Closing stdin (`read_line` returns 0 bytes) exits the loop.
  - Errors print `^` markers under the typed line. Zero-width spans (end of input) still get one marker.