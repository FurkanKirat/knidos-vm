# Future Features

## Bytecode & VM (v2+)

### Constant pool deduplication via hash table
- **Decision:** Store identical constant values once in the `Chunk`'s constant pool by looking them up in a `HashMap<ConstantKey, usize>` during compilation, reusing the existing index when a match is found.
- **Why:** Prevents duplicating identical literals (e.g. `42` or `3.14` repeated across expressions) in the constant vector, keeping bytecode chunks compact and reducing cache pressure.
- **Consequences:**
  - `f64` in Rust does not implement `Eq` or `Hash` due to `NaN` semantics (`NaN != NaN`) and signed zeros (`+0.0` vs `-0.0`).
  - Numeric constants must be wrapped in a custom key type (e.g. normalizing or hashing via `f64::to_bits()`) before insertion so bitwise-identical floats map to the same slot.
  - Adds `O(1)` amortized hash lookup overhead and temporary memory usage during compilation, though the lookup map can be dropped once compilation finishes.
  - Constant pool indices (`u8` / `u16` operands) stretch further in large scripts before requiring extended-width `OpCode` variants (such as `OpConstantLong`).

### Raw byte-encoded instructions (`Vec<u8>`)
- **Decision:** Migrate bytecode representation from Rust `enum` variants to a compact `Vec<u8>` stream once the instruction set stabilizes.
- **Why:** Reduces per-instruction memory footprint (avoiding enum tag and alignment padding overhead) and improves instruction cache locality in the VM dispatch loop.
- **Consequences:**
  - Loses compile-time exhaustive pattern matching; decoding multi-byte operands requires manual index arithmetic and helper methods.
  - Requires a dedicated disassembler module for human-readable debug output.

## Language & Runtime

### Variables & symbol table
- **Decision:** Introduce global and local variable bindings resolved via a compile-time symbol table (for locals) and a runtime hash map (for globals).
- **Why:** Enables stateful programs beyond single-expression evaluation while keeping local variable access `O(1)` via stack slot indexing.

### Control flow (`if` / `else` / `while`)
- **Decision:** Implement conditional and unconditional jump instructions (`JumpIfFalse`, `Jump`, `Loop`) using backpatching during compilation.
- **Why:** Avoids multi-pass AST rewriting by emitting placeholder jump offsets and patching them once the target instruction offset is known.