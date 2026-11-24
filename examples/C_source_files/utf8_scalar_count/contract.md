Expose the following Rust interface and use it in the standalone program.

```rust
pub fn valid_second_byte(lead: u8, next: u8) -> bool
```

Return whether these two bytes can start a multibyte Unicode scalar in UTF-8.
The lead must be C2–F4, and the next byte must be 80–BF. The special leads E0,
ED, F0, and F4 narrow the next byte to A0–BF, 80–9F, 90–BF, and 80–8F,
respectively. Use this helper for each multibyte scalar, then check the
remaining continuation bytes and truncation. The proof covers all pairs
of bytes for this prefix check.
