**Purpose:** Read two integers from stdin; if both are within [-1e9, 1e9], print them separated by a space (order: first then second). Otherwise print `invalid`.

**C input/output contract:** Reads two `%lld` values; prints `first second\n` or `invalid`.

**Defect:** The `saved` pointer is captured before the second `snprintf`, but both calls share `buffer[32]`, so `saved` still points at the first value’s bytes. Since `snprintf` truncates the old contents, `saved` becomes a dangling pointer to freed/overwritten memory — a use-after-free / buffer reuse bug.

**Fix (safe Rust):** Read both values into separate owned `String`s (no shared buffer). Example:
```rust
let (a, b) = scan_two()?;
if a.ok() && b.ok() { println!("{} {}", a.unwrap(), b.unwrap()); }
else { println!("invalid"); }
```
Skip C’s `%11lld` width limit; it only prevents overflow, not needed for validation.

**Boundary cases:** Reject exactly ±1,000,000,000 as invalid (bounds are exclusive). Reject any missing input, whitespace-only input, or non-numeric token.
