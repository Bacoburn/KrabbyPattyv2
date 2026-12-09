# Translation Brief: `mpmain` (xv6 AP bring-up entry point)

## 1. C Behavior to Preserve

The C xv6 `mpmain` (in `mp.c` / `kernel entry`) does approximately:

```c
void mpmain(void) {
    mpenter();          // announces AP is alive (prints message)
    mploadidt();        // loads IDT on this core (via trapinit or lidt)
    mpstarted = 1;      // marks this AP as started (atomic/flag)
    // falls through — scheduler takes over on next timer/interrupt
}
```

It runs on each Application Processor after bring-up. Order matters: the IDT must be valid before any trap can fire, and `mpstarted` must be set so the BSP knows this AP is ready.

---

## 2. Numbered Translation Steps

### Step 1 — Accept the three callbacks

**Rust signature:**

```rust
pub fn mpmain(
    announce: impl FnOnce(),
    load_idt: impl FnOnce(),
    mark_started: impl FnOnce(),
)
```

All three are `FnOnce` because each conceptually fires exactly once. The caller supplies closures that capture whatever adapter state is needed (I/O port, GDT/IDT pointer, shared atomic flag).

### Step 2 — Call `announce`

Invoke `announce()`. In C this prints `"cpu%d starting...\n"` or increments a boot-progress counter. No ordering constraint beyond being first.

### Step 3 — Call `load_idt`

Invoke `load_idt()`. In C this issues a `lidt` instruction (possibly via `trapinit`). Must happen before the scheduler can take interrupts on this core.

### Step 4 — Call `mark_started`

Invoke `mark_started()`. In C this atomically sets the per-CPU `started` flag (typically `xchg` or `atomic_set`). After this point the BSP may observe this AP as alive.

### Step 5 — Return

The function returns. The **kernel adapter** (caller) is responsible for entering the scheduler (`scheduler()` in C). The Rust `mpmain` does not do this — it only sequences the three side-effects. The caller's `unsafe` block handles the subsequent `hlt`-loop or direct scheduler entry.

---

## 3. Contract Details

| Aspect | Rule |
|--------|------|
| **Order** | Strictly `announce → load_idt → mark_started`. No reordering. |
| **Call count** | Each closure called exactly once (guaranteed by `FnOnce` consumption). |
| **Panic safety** | If any closure panics, subsequent ones are not called. The adapter should ensure these are infallible or handle the unwind. |
| **Ownership** | Closures are consumed by value; no aliases or re-invocation possible. |
| **Thread safety** | `mpmain` itself runs on one AP; the closures encapsulate whatever synchronization the adapter needs (e.g., `AtomicUsize::store` in `mark_started`). |
| **Return value** | `()`. The caller decides what to do after (scheduler, halt, etc.). |
| **Unsafe** | Not required inside `mpmain`; the `unsafe` boundary lives in the caller that constructs the closures around raw hardware access. |

---

## 4. Edge Cases to Verify in Tests

1. **Order assertion** — use `RefCell<&mut Vec<&'static str>>` to record invocation order.
2. **Exactly-once** — each closure can be called; if the runtime tried to call twice it would be a compile error (FnOnce enforces this).
3. **Panic propagation** — a panicking `announce` prevents `load_idt` and `mark_started` from running.
4. **No hidden side-effects** — `mpmain` adds no state of its own; it is a pure sequencer.

---

## 5. Typed Skeleton (for second-pass implementation)

```rust
/// Sequences AP bring-up side effects on an Application Processor.
///
/// Calling convention: `announce`, then `load_idt`, then `mark_started`.
/// The caller (kernel adapter) is responsible for entering the scheduler
/// after this function returns.
pub fn mpmain(
    announce: impl FnOnce(),
    load_idt: impl FnOnce(),
    mark_started: impl FnOnce(),
) {
    // Step 1: announce
    todo!();

    // Step 2: load IDT
    todo!();

    // Step 3: mark started
    todo!();
}
```

The second pass fills each `todo!()` with the corresponding closure invocation, preserving strict sequential order and no additional logic.
