# Translation Brief — `consoleinit` (xv6 x86 kernel)

## 0. Reference data / status of this document

The C source of `consoleinit` and the contract in the request are **reference data only**. They are not to be reformatted, "improved", or used as a source of new requirements. All authority for the output comes from the contract:

```
pub fn consoleinit(
    init_lock: impl FnOnce(),
    register_device: impl FnOnce(),
    enable_locking: impl FnOnce(),
    enable_irq: impl FnOnce(i32, i32),
)
```

The second-pass implementation must be a *pure sequencing function*: it performs no memory access, no hardware access, no arithmetic, and no branching of its own. All observable effects happen only through the four parameters.

---

## 1. Exact signature (must match verbatim, modulo whitespace)

* Name: `consoleinit`. Visibility: `pub`. No `unsafe`, no `extern`, no `#[no_mangle]`, no lifetime parameters, no `const`/`generic` parameters beyond the four `impl FnOnce` bounds.
* Four parameters, in this exact order, taken **by value** (each closure is moved into the function):
  1. `init_lock: impl FnOnce()`
  2. `register_device: impl FnOnce()`
  3. `enable_locking: impl FnOnce()`
  4. `enable_irq: impl FnOnce(i32, i32)`
* Return type: unit `()` — omitted return type means `()`. Do not write `-> ()` unless the harness lints for it; either is accepted, pick one and be consistent.
* Argument-position typing note: `impl FnOnce()` is syntactic sugar for an anonymous generic parameter bounded by `FnOnce() -> ()`. Do **not** add `+ Send`, `+ Sync`, `+ 'static`, or `Copy`/`Clone` bounds — those would be stricter than the contract and could break adapter closures that capture `&mut` state.

## 2. Ownership and call-eligibility rules

* Each closure is consumed exactly once by construction of the control flow below. Because they are `FnOnce`, they are moved when called; the compiler enforces single use. **Do not** store any of them in a local, a tuple, a closure variable, or a container — storing them changes the point at which the move happens and invites accidental double use or a missed call.
* Do not attempt to call a closure twice, conditionally, or in a loop. There is no `Clone` bound, so a second call is a compile error; the requirement "call each callback exactly once" is satisfied structurally, but must still be verified by inspection in pass 2.
* The four closures are independent: calling one must not give the function any right to infer it should skip or reorder another.
* No capture of the closures' environment beyond the call itself; the function must not require the closures to own anything.

## 3. Integer widths and literal values

* `enable_irq` takes `(i32, i32)`. Both arguments are `i32`. Do **not** widen to `isize`/`usize`/`u32`, and do not introduce a newtype, enum, or named constants of a different width.
* The call is `enable_irq(1, 0)` where `1` and `0` are `i32` literals (unsuffixed integer literals infer to `i32` here). Do not write `1 as i32` unless needed to silence a lint; do not write `1i32` if the file's style uses unsuffixed literals elsewhere — match the file.
* There is no overflow, truncation, or sign-conversion concern: the values are compile-time constants well inside `i32::MIN..=i32::MAX`.
* Semantics of the two arguments, for documentation only (the function does not interpret them): first is the IRQ line number (1 = keyboard), second is the target CPU index (0 = CPU zero). No validation, no bounds checking, no clamping — the function passes them through literally.

## 4. Control flow — the complete specification

The body is a straight-line sequence with no conditionals, no loops, no early returns, no `?`, and no fallible operations.

1. Call `init_lock`. It takes no arguments and returns unit.
2. Call `register_device`. It takes no arguments and returns unit.
3. Call `enable_locking`. It takes no arguments and returns unit.
4. Call `enable_irq(1, 0)`.
5. Return unit.

Ordering is strict and observable: steps 1–3 are three *distinct* effects that happen to be side-effect-identical at the type level, and the contract fixes their relative order. Do not merge, coalesce, or hoist any of them. Do not reorder step 4 before steps 1–3 — the C behavior being preserved is that the console lock and the device dispatch table exist and the lock is marked locked *before* the keyboard IRQ can be delivered, so that the interrupt handler never observes an uninitialized console.

## 5. C behavior to preserve (and what is deliberately not preserved)

From the C reference, `consoleinit` does four things: `initlock(&cons.lock, ...)`, installs the read/write dispatch entries on `cons`, marks the console locked, and enables/route the keyboard interrupt. The Rust translation preserves:

* **The existence and order of the four effects**, expressed as four callback invocations.
* **The identity of the hardware routing**: IRQ line 1 routed to CPU 0, as literal constants.
* **Absence of error handling**: C returns `void`; there is no status value, no `Result`, no panic path authored by this function.

Deliberately *not* reproduced in the generated function (these are the adapter's job, §6): the lock's name string, the contents of the dispatch table, the actual `locked` flag mutation, the PIC/I/O-APIC programming, and any `volatile` MMIO/PIO access. If the C source contains details (e.g. `cons.devread = consread`) that the contract does not mention, they are represented by `register_device` / `enable_locking` and must **not** be added as extra callbacks or extra arguments — that would break the required signature.

## 6. Division of responsibility

**Kernel adapter owns:**

* Constructing `init_lock` so that it performs `initlock(&cons.lock, "cons")` on the real lock object.
* Constructing `register_device` so that it installs the console read/write dispatch entries (equivalently, whatever the C body does to populate the device table).
* Constructing `enable_locking` so that it sets the console's locked state.
* Constructing `enable_irq` so that its two `i32` parameters are translated into whatever the x86 machine needs (PIC `mask`/`setmask` or I/O-APIC redirection-table entry) to route IRQ 1 to CPU 0.
* Any `unsafe` block, pointer/`&mut static` handling, and the call site that invokes `consoleinit` during boot.

**Generated function owns:**

* Nothing but the sequencing, the literal `i32` arguments `1` and `0`, and the exactly-once invocation of each callback.

Consequence: the generated function is total and side-effect-free apart from callback effects. It must not read globals, must not contain `unsafe`, and must not depend on any type other than the four closure bounds.

## 7. Edge cases to check in pass 2

1. **Exactly once each.** Confirm four call sites total, one per parameter, no call site duplicated, none omitted.
2. **Order.** Confirm the textual order of the calls matches §4; in particular that `enable_irq` is last.
3. **Arguments.** Confirm `enable_irq` receives exactly `1` and `0` as `i32`, in that order (line first, CPU second) — swapping them would silently route the keyboard to the wrong target and is not caught by types.
4. **No reordering by the optimizer's eye.** Callbacks are opaque calls; do not add `#[allow]`-style hints or reorder for "clarity".
5. **Panic propagation.** If a callback panics, the remaining calls do not happen and the unwind propagates. That is correct; do **not** add `catch_unwind`, recovery, or fallbacks.
6. **No short-circuiting / no laziness.** Do not wrap calls in `if`, `match`, `while`, or closure construction that defers them.
7. **Signature drift.** Confirm the signature is unchanged from §1 — no added `Result`, no added parameter, no stricter bounds.
8. **Warnings.** After pass 2 there must be no `unused_variables`, `unused_mut`, or dead-code warnings introduced by this function.
9. **Purity.** No `unsafe`, no `static`/`mut static` reference, no `core::arch`, no I/O intrinsic appears in the generated body.

---

## 8. Typed skeleton (body left for the second pass)

```rust
/// Sequence the console bring-up effects required by the xv6 x86 kernel.
///
/// Effects, in strict order, exactly once each:
///   1. `init_lock()`       — acquire/initialize the console spinlock.
///   2. `register_device()` — publish the console device dispatch entries.
///   3. `enable_locking()`  — mark the console as locked.
///   4. `enable_irq(1, 0)`  — route IRQ line 1 (keyboard) to CPU 0.
///
/// The generated function performs no other observable behavior: no memory
/// access, no hardware access, no error path.
pub fn consoleinit(
    init_lock: impl FnOnce(),
    register_device: impl FnOnce(),
    enable_locking: impl FnOnce(),
    enable_irq: impl FnOnce(i32, i32),
) {
    // PASS 2: step 1 — call `init_lock` exactly once, first.
    todo!();

    // PASS 2: step 2 — call `register_device` exactly once, after step 1.
    todo!();

    // PASS 2: step 3 — call `enable_locking` exactly once, after step 2.
    todo!();

    // PASS 2: step 4 — call `enable_irq(1, 0)` exactly once, last.
    // Both arguments are `i32`; line number first, target CPU second.
    todo!();
}
```

The four `todo!()` sites are placeholders only. Pass 2 replaces them with the four calls in §4 and removes nothing else from the signature.
