# Translation Brief: `kernel_main`

## Source Reference

The C `kernel_main` in xv6's `main.c` is a flat sequence of initialization calls with no branching, no error handling, and no arguments. It returns `void`.

---

## Translation Contract

### 1. Signature

```rust
pub fn kernel_main(run: impl FnMut(BootStep));
```

- **Visibility:** `pub` — exposed as a kernel module item.
- **Parameter:** `run` is an `impl FnMut(BootStep)` closure supplied by the harness.
- **Return:** `()` — mirrors the C `void` return.
- **No generics beyond `impl FnMut`, no `where` clauses, no lifetime annotations on the function itself.**

### 2. Ordering Requirement

Call `run` exactly 18 times, in this literal order, stopping after `FirstProcess`:

| # | Variant            |
|---|--------------------|
| 1 | EarlyAllocator     |
| 2 | KernelPageTable    |
| 3 | DiscoverProcessors |
| 4 | LocalApic          |
| 5 | Segments           |
| 6 | LegacyPic          |
| 7 | IoApic             |
| 8 | Console            |
| 9 | Serial             |
|10 | ProcessTable       |
|11 | TrapVectors        |
|12 | BufferCache        |
|13 | FileTable          |
|14 | Disk               |
|15 | ApplicationProcessors |
|16 | RemainingAllocator |
|17 | FirstProcess      |

(17 entries — the table has 17 rows; `FirstProcess` is #17. The spec lists 17 variants. Verify count against the enumeration.)

### 3. Control Flow

- Flat, straight-line. No branching, no loops, no early returns, no error propagation.
- Each call is a single invocation of `run(variant)`.
- The function must not panic, must not allocate, must not contain unreachable code.

### 4. C Behavior Preserved

- The C `kernel_main` calls each subsystem init exactly once, in source order.
- No subsystem is called conditionally.
- No return value is inspected.
- After `kernel_main` returns, C falls through to `cpu boot` common setup (`mpmain` / `monitor`). The Rust translation does **not** model this; the harness owns post-boot control flow.

### 5. Edge Cases the Implementation Must Handle

1. **Closure reentrancy:** `run` could, in theory, call `run` recursively. The function should not guard against this (xv6 doesn't), but the signature must permit it (use `FnMut`, not `Fn`).
2. **Exhaustiveness:** The sequence of variants must match the `BootStep` enum exactly. If the enum is extended, this function must be updated — but that is a harness concern.
3. **No drop / no cleanup:** xv6 never tears down these subsystems. Do not add cleanup logic.
4. **Panic safety:** The function is `extern "C"`-compatible in spirit (called from assembly or bare-metal startup). It must not unwind. Use `#[no_mangle]` only if the harness requires it — otherwise leave linkage to the harness.

### 6. Ownership & Borrow Rules

- `run` is consumed by value (moved in). The closure is not stored beyond the function body.
- `BootStep` is a `Copy` type (presumably a simple enum with no payload). Each variant is moved/copied into `run`.
- No `unsafe` is required inside the function body unless the harness mandates it for linkage attributes.

### 7. Kernel Adapter Responsibilities (outside this function)

| Responsibility | Owner |
|---|---|
| Defining the `BootStep` enum | Harness / kernel crate |
| Calling `kernel_main` from boot assembly | Kernel adapter |
| Dispatching each `BootStep` to a real init routine | Harness closure body |
| Post-boot CPU setup (`mpmain`) | Kernel adapter |
| Providing `#[no_mangle]` or `#[export_name]` if needed for ABI | Kernel adapter / build config |

### 8. Generated Function Responsibilities (inside `kernel_main`)

- Consume `run`.
- Invoke `run(BootStep::Variant)` exactly 17 times in order.
- Return `()`.

---

## Typed Skeleton (body left for second pass)

```rust
/// Calls `run` with each [`BootStep`] variant in the canonical
/// xv6 boot order. Stops after `FirstProcess`.
///
/// # Panics
/// Never, provided `run` does not panic.
pub fn kernel_main(run: impl FnMut(BootStep)) {
    todo!("second pass: invoke run in order")
}
```

---

## Checklist for Second Pass

- [ ] Replace `todo!()` with exactly 17 `run(BootStep::…)` calls.
- [ ] Verify variant order matches the table above.
- [ ] Confirm no additional logic (no loops, no conditionals).
- [ ] Confirm the function compiles under `#![no_std]`.
- [ ] Confirm no `unsafe` is introduced unless required by linkage.
