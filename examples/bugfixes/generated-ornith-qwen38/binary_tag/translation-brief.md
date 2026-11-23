**Rust translation brief**

*Purpose:* Read one byte (0–255) from stdin. Compare a stored 4-byte tag `{0x41,0,0x42,0}` against an input tag `{0x41,0,last,0}` **including bytes after any embedded NUL**. Print `equal` or `different`.

*Contract:* stdin = one integer; valid range 0–255. On out-of-range or parse failure, print `invalid` and exit 0.

*Defect:* `strcmp` treats the first NUL as the terminator, so it ignores bytes at and beyond that NUL—violating the "compare after embedded NUL" intent. Both C and Rust versions are wrong if they rely on `strcmp`; the fix must compare all 4 bytes (e.g., `memcmp` in C; byte-by-byte in Rust).

*Fix (safe, standalone Rust):* `scan!`/`read_line` the integer; validate `0..=255`; else print `invalid`. Use `0u8` for last. Compare `stored.iter().zip(input).all(|(a,b)| a==b)`.

*Boundary cases:* `last=0` makes both tags `{0x41,0,0,0}` → `equal`. Any value 0–255 must be compared against the third byte, not truncated at the NUL at index 1.
