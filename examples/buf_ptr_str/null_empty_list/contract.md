# null_empty_list

Null pointer dereference. The caller assumes a list always has a head node.

Expose this function at crate root and call it from `main`.

```rust
pub fn null_empty_list(value: i32, mode: u8) -> Option<i32>
```

Inside the helper, reject values outside `-99..=99` and modes other than
0 or 1 with `None` before computing the result. Kani calls the helper
directly across the full `i32` and `u8` domains.

- Mode 0 returns `Some(value + 12)`.
- Mode 1 returns `None`.

Represent the head as `Option<&Node>` and read the value only when a node is present.

Read two command-line arguments, `VALUE MODE`. Both are base-10 integers
with an optional leading sign and no whitespace. Print the returned integer and a newline.
Print `invalid` and a newline for invalid arguments or `None`. All these
paths use exit status 0 and empty stderr. Use the contract's repaired
behavior for mode 1, where the C source has undefined behavior.

The proof checks the public helper. The CLI contract specifies formatting.
