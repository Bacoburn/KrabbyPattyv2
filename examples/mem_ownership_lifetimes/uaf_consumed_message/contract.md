# uaf_consumed_message

Use-after-free. A consumer takes ownership and frees a message while a caller still uses a borrowed view.

Expose this function at crate root and call it from `main`.

```rust
pub fn uaf_consumed_message(value: i32, mode: u8) -> Option<i32>
```

Inside the helper, reject values outside `-99..=99` and modes other than
0 or 1 with `None` before computing the result. Kani calls the helper
directly across the full `i32` and `u8` domains.

- Modes 0 and 1 return `Some(2 * value + 3)`.

Compute the code before transferring ownership or have the consuming helper return the code it took from the message.

Read two command-line arguments, `VALUE MODE`. Both are base-10 integers
with an optional leading sign and no whitespace. Print the returned integer and a newline.
Print `invalid` and a newline for invalid arguments or `None`. All these
paths use exit status 0 and empty stderr. Use the contract's repaired
behavior for mode 1, where the C source has undefined behavior.

The proof checks the public helper. The CLI contract specifies formatting.
