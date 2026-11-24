Expose the following Rust interface and use it in the standalone program.

```rust
pub fn fold_word_byte(byte: u8) -> Option<u8>
```

Return the lowercase ASCII letter for each uppercase or lowercase ASCII
input letter. Return None for other input bytes, marking a word boundary.
Use this helper while tokenizing before updating word counts.
