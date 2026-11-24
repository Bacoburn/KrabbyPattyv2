Expose the following Rust interface and use it in the standalone program.

```rust
pub fn csv_step(state: u8, byte: u8) -> Option<(u8, bool)>
```

Implement one transition for a byte before the line ending. The states are
0 for field start, 1 for unquoted text, 2 for quoted text, and 3 for just
after a quote. Return the next state and whether the byte separates
fields. In quoted text a quote transitions to state 3 and other bytes stay
quoted. A comma outside quoted text resets to 0 and separates fields. A
quote at state 0 or 3 enters state 2. A quote in state 1, any other byte
in state 3, and an invalid state return None. Other bytes in state 0 or 1
enter state 1. Call this helper from the line parser.
