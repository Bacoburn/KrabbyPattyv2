**Translation Brief #1: `picinit`**

**1. Objective**  
Translate the C function `picinit()`—responsible for masking all IRQs on the Intel 8259 Programmable Interrupt Controller (PIC)—into a Rust function with an abstraction over low-level port I/O.

**2. Source C Behavior (Reference)**  
- Sends two writes to PIC command/data ports:
  - Master PIC mask register: port `0x21` (OCW1 for master), value `0xff`
  - Slave PIC mask register: port `0xa1` (OCW1 for slave), value `0xff`
- Executes *exactly two* write operations, in *that order*.
- Does not read from any port.
- Does not depend on any global state (pure in behavior).
- Assumes port I/O is safe (x86 kernel runs in ring 0, direct port access allowed).
- In xv6, this is used at boot to disable all hardware interrupts.

**3. Rust Signature & Contract**  
- **Name:** `picinit`  
- **Visibility:** `pub`  
- **Signature:**  
  ```rust
  pub fn picinit(write: impl FnMut(u16, u8))
  ```
- **Parameter semantics:**  
  - `write`: A mutable-capturing closure (or function pointer) that takes `(port: u16, value: u8)`.  
    - Must be called with `write(0x21, 0xff)` first, then `write(0xa1, 0xff)`.  
    - Must be called *exactly twice*, no more, no fewer.  
- **Return type:** `()`  
- **Safety contract:**  
  - The caller is responsible for ensuring the `write` closure performs *safe and correct* port I/O (e.g., uses `inb`/`outb` or equivalent, respects I/O privilege level).  
  - This function is `unsafe`-agnostic: it does not require `unsafe`, because port I/O safety is delegated to the `write` closure’s implementation.  
- **Determinism:**  
  - The two calls must be in fixed order: master first, then slave. Reordering violates hardware initialization semantics.  
- **Edge cases to check (by caller or environment):**  
  - No validation *inside* this function (per xv6 design: no error recovery, no retries).  
  - If port I/O is unavailable or misconfigured, failure manifests as system hang or undefined behavior—this is acceptable for early boot code.

**4. Responsibilities**  
| Part | Responsibility |
|------|----------------|
| **`picinit` (generated function)** | • Capture `write` closure<br>• Invoke `write(0x21, 0xff)`<br>• Invoke `write(0xa1, 0xff)`<br>• No branching, loops, or error paths<br>• Enforce order via control flow (sequence of two calls) |
| **Kernel adapter / caller** | • Provide a `write` closure that actually performs port I/O (e.g., via `x86::io::out8`)  
| • Ensure CPU is in appropriate privilege mode (ring 0)  
| • Guarantee `write` is side-effecting (not optimized away)  
| • Handle any port I/O errors (e.g., panic, triple-fault, etc.) |

**5. Control-flow Steps**  
1. Accept `write: impl FnMut(u16, u8)` by value (owned closure).  
2. Invoke `write(0x21, 0xff_u8)` — *master PIC OCW1*.  
3. Invoke `write(0xa1, 0xff_u8)` — *slave PIC OCW1*.  
4. Return `()`.  
No conditional logic; no fallibility; no resource cleanup.

**6. Integer Types & Bounds**  
| C Type | Rust Type | Width | Valid Range | Notes |
|--------|-----------|-------|-------------|-------|
| `unsigned char` (8-bit port value) | `u8` | 8 | 0..=255 | Mask value is `0xff` (all 8 IRQs disabled). |
| `unsigned short` (16-bit port address) | `u16` | 16 | 0..=65535 | Port `0x21`, `0xa1` are standard PIC ports. |

**7. Ownership & Borrowing Rules**  
- `write` is consumed by value (not borrowed), as the closure may be dropped after two calls.  
- No shared mutable state inside `picinit`; no `&mut` aliasing conflicts.  
- Closure may capture variables, but they must be `Send` + `'static` *only if* `picinit` is called from async contexts (irrelevant here: called once in `main`/`kinit`, in single-threaded kernel).

**8. Typed Skeleton (to be filled in second pass)**  
```rust
pub fn picinit(mut write: impl FnMut(u16, u8)) {
    // Step 1: Mask master PIC
    // write(0x21, 0xff);

    // Step 2: Mask slave PIC
    // write(0xa1, 0xff);
}
```
→ *Fill in the two commented lines exactly as indicated.*

**9. Edge Cases to Validate (by test or caller, not in `picinit`)**  
- `write` closure must be invoked *at least twice* — failure to call both = misconfigured PIC.  
- Values passed must be exactly `(0x21, 0xff)` and `(0xa1, 0xff)` — no off-by-one, no endian confusion.  
- No other side effects (e.g., no accidental reads, no delays) — though delays might be acceptable, they are not required.  
- Reentrancy: `picinit` must not be re-entrant; caller must guarantee it is only invoked during boot (no interrupts enabled, single CPU).  

This brief is ready for the second pass, where you implement the body.
