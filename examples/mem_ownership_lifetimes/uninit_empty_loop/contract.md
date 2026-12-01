# uninit_empty_loop

Uninitialized read. Assume a loop wrote its last result even when it ran zero times.

Expose this function at the root of the standalone Rust program and call it from `main`.

```rust
pub fn uninit_empty_loop(value: i32, mode: u8) -> Option<i32>
```

Implement the public helper in this order.

1. Inside `uninit_empty_loop`, return `None` immediately if `mode != 0` or
   `!(-99..=99).contains(&value)`. The harness calls the helper directly,
   so this guard applies even when `main` also validates arguments.
2. After the guard, the three C loop items are `value`, `value + 1`, and
   `value + 2`. Return `Some(value + 2)`, the last item. The guard makes this
   addition safe.

Mode 1 models an empty loop. Its C path reads an uninitialized variable.
Rust represents the missing result with `None`. Modes greater than 1 are
invalid and also return `None`.

For example, `(-99, 0)` returns `Some(-97)`, while `(99, 0)` returns
`Some(101)`. Both `(i32::MIN, 0)` and `(i32::MAX - 1, 0)` return `None`
before adding. `(7, 1)` and `(7, 2)` also return `None`.

Read exactly two command-line arguments, `VALUE MODE`. Each is a base-10
integer with an optional leading sign and no whitespace. Print the integer
on its own line for `Some`, or `invalid` on its own line for `None` or invalid
arguments. All these paths exit zero with empty stderr.

The proof compares the function result to the contract for all `i32` values
and `u8` modes.
