# Translation Brief: `procdump`

## 1. Overview

Translate the xv6 C function `procdump` into an idiomatic Rust function that delegates all I/O and hardware interaction through injected closures. The generated function owns only local iteration logic and label selection; no heap allocation is permitted.

---

## 2. Public Signature

```rust
pub fn procdump(
    count: usize,
    read_state: impl FnMut(usize) -> i32,
    print_process: impl FnMut(usize, &'static core::ffi::CStr),
    read_stack: impl FnMut(usize) -> [u32; 10],
    print_pc: impl FnMut(u32),
    end_line: impl FnMut(),
)
```

No return type (`()`). No generic lifetime parameters on the closures themselves.

---

## 3. Control-Flow Steps

| Step | Description |
|------|-------------|
| 3.1 | Iterate `i` from `0` to `count` (exclusive) in order. |
| 3.2 | Call `read_state(i)` exactly once per index. Store the result as `state: i32`. |
| 3.3 | If `state == 0`, skip to the next iteration (unused slot produces no output). |
| 3.4 | Select the label `&'static CStr` for `state` using the mapping in §4. |
| 3.5 | Call `print_process(i, label)`. |
| 3.6 | If `state == 2` only, call `read_stack(i)` to obtain `[u32; 10]`. Iterate that array from index `0`. For each element, if the value is `0`, stop iterating (break). Otherwise call `print_pc(value)`. |
| 3.7 | Call `end_line()` once for every slot that was printed (i.e., every slot where `state != 0`). |

---

## 4. State-to-Label Mapping

| `i32` value | `&'static CStr` literal | Length |
|-------------|------------------------|--------|
| 1 | `c"embryo"` | 6 bytes |
| 2 | `c"sleep "` | 6 bytes (trailing space) |
| 3 | `c"runble"` | 6 bytes |
| 4 | `c"run   "` | 6 bytes (three trailing spaces) |
| 5 | `c"zombie"` | 6 bytes |
| any other (negative or ≥ 6) | `c"???"` | 3 bytes |

The six known labels are deliberately six bytes wide in C to align with the process-state column. Preserve the exact byte content, including trailing spaces.

---

## 5. Ownership & Borrow Rules

- The closures are consumed as `impl FnMut`; the generated function does not store them—it calls them in place.
- `read_stack` returns an owned `[u32; 10]` (array on the stack); no reference escaping the iteration step is kept.
- The `&'static CStr` labels are compile-time constants; no lifetime issues arise.
- No allocation, no `Box`, no `Vec`.

---

## 6. Integer Widths & Types

| Concept | Type | Notes |
|---------|------|-------|
| Loop counter / slot index | `usize` | Matches `count` |
| State value returned by `read_state` | `i32` | Can be negative (treated as unknown) |
| PC / stack word | `u32` | Unsigned, 32-bit |
| Stack array | `[u32; 10]` | Fixed size, no heap |

---

## 7. Edge Cases to Verify

| # | Edge case | Expected behavior |
|---|-----------|------------------|
| 7.1 | `count == 0` | Function returns immediately; no closure called. |
| 7.2 | `state` is negative (e.g., `-1`) | Produces label `c"???"` (caught by the "other" branch). |
| 7.3 | `state == 2` and first word of stack is `0` | `print_pc` is never called for that slot; `end_line` is called once. |
| 7.4 | `state == 2` and all ten words are nonzero | All ten calls to `print_pc` occur. |
| 7.5 | `state` is a large positive value (≥ 6) | Produces label `c"???"`. |
| 7.6 | No lock is acquired around `read_state` | Matches C behavior (racy read without kernel lock). Document as intentional. |

---

## 8. Division of Responsibilities

### Kernel Adapter (caller / test harness)

- Provides `count` derived from `NPROC` (the kernel's process-table size).
- Implements `read_state` to read `p.state` from the global process table **without** acquiring a spinlock, matching the C original's lack of synchronization.
- Implements `print_process` to format and emit the row (typically into a `uart` or console buffer).
- Implements `read_stack` to return the saved `trapframe->eip` and parent-trace PCs (up to 10 words) from `p.trapframe`.
- Implements `print_pc` to format a single PC value.
- Implements `end_line` to emit a newline or record a line boundary.

### Generated `procdump` function

- Owns iteration logic (the `for` loop).
- Owns state classification (match on `i32`).
- Owns the short-circuit logic for reading stack words (stop at first zero).
- Does **not** know about process tables, locks, or I/O buffers.

---

## 9. Typed Skeleton (Body Left for Second Pass)

```rust
#![no_std]
extern crate core;

/// Dump the process table, one line per occupied slot.
///
/// Mirrors the xv6 C `procdump` but delegates all observation and
/// output through injected closures so the logic is testable without
/// hardware.
pub fn procdump(
    count: usize,
    read_state: impl FnMut(usize) -> i32,
    print_process: impl FnMut(usize, &'static core::ffi::CStr),
    read_stack: impl FnMut(usize) -> [u32; 10],
    print_pc: impl FnMut(u32),
    end_line: impl FnMut(),
) {
    let mut read_state = read_state;
    let mut print_process = print_process;
    let mut read_stack = read_stack;
    let mut print_pc = print_pc;
    let mut end_line = end_line;

    for i in 0..count {
        // 1. Read state for slot `i`.
        // 2. Skip if state == 0.
        // 3. Select the label via match.
        // 4. Print the process line.
        // 5. If state == 2, read stack and print PCs (stop at first 0).
        // 6. Call end_line.

        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec::Vec;

    // Tests will be added in the second pass, exercising:
    // - empty table (count == 0)
    // - all unused slots
    // - mix of states including negative
    // - state 2 with leading zeros in stack
    // - state 2 with full stack (no zero)
}
```

---

## 10. Notes for the Second Pass

- The `match` on `i32` should use a wildcard `_ =>` arm for the unknown label.
- Shadow or bind each closure to `mut` local to satisfy the `FnMut` call requirement when closures are passed as `impl FnMut`.
- The stack iteration for state 2 can use `.iter().take_while(|&&w| w != 0)` or an explicit loop with `break`.
- No `unsafe` is required inside `procdump` itself; all unsafe concerns live in the kernel adapter.
