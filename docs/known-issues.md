# Known Issues

Current limitations. Each one is a known trade-off rather than a bug that went unnoticed.

## Language

### `i64::MIN` cannot be written as a literal
- **Symptom:** `-9223372036854775808` fails with `InvalidNumber`.
- **Cause:** There are no negative literals. `-` is a separate token (unary minus), so the lexer sees the literal `9223372036854775808`, which is one above `i64::MAX`.
- **Workaround:** `-9223372036854775807 - 1`
- **Status:** Will not fix. Supporting this would require the lexer to know about parser context. C and Rust have the same quirk.

## Error reporting

### Underlines for parenthesized expressions stop before `)`
- **Symptom:** In `3/(2-2)`, the division-by-zero underline covers `3/(2-2` and leaves out the closing parenthesis.
- **Cause:** A parenthesized expression takes the span of the expression inside it, and a binary node's span ends where its right operand ends.
- **Fix:** In the parser, widen the parenthesized expression's span from `(` to `)`.

### Runtime errors underline the whole binary expression
- **Symptom:** In `1 / (2 - 2)`, the whole expression is underlined, not just `/`.
- **Cause:** `Expr` does not store the operator token's own span, so the compiler tags the instruction with the span of the whole node.
- **Fix:** Store the operator span in `Binary`/`Unary` nodes and use it for the instruction.

### Underline alignment depends on terminal echo
- **Symptom:** The `^` markers are printed directly under the line the user typed. When input is piped (`cargo run < input.txt`), the source line isn't echoed and the markers have nothing to align with.
- **Notes:** Adding a prompt will also require offsetting the markers by the prompt's width.

### Tabs and multi-byte characters misalign the underline
- **Symptom:** Spans are byte offsets, and the underline uses one space or `^` per byte. A tab before the error shifts the markers. A multi-byte character (e.g. `ğ`) gets two `^` markers even though it is one visible column wide.
- **Fix:** When printing, copy tabs from the input line and count characters rather than bytes.

## Implementation

### No recursion depth limit
- **Symptom:** Very deeply nested input (thousands of nested parentheses or unary minuses) can overflow the native stack.
- **Cause:** The parser and compiler are recursive.
- **Fix:** Track nesting depth in the parser and return an error past a fixed limit.

### Float results print at full precision
- **Symptom:** `0.1 + 0.2` prints `0.30000000000000004`.
- **Cause:** This is standard IEEE 754 behaviour. Floats are printed with Rust's `{:?}` formatting so that `2.0` and `2` stay distinguishable.
- **Status:** Expected behaviour, not planned to change.
