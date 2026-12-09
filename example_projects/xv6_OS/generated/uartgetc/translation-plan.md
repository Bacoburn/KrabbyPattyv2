**Translation Brief: `uartgetc` (C-to-Rust Kernel Function)**  
*Target: xv6 x86 kernel UART polling input*

---

### **1. Control-Flow Steps**

1. **Presence Check**  
   - If `present == false`, return `-1` immediately without invoking `status` or `read`.

2. **Status Sampling**  
   - If `present == true`, invoke `status()` **once** to obtain the UART line status byte.  
   - **Do not** invoke `read()` at this stage.

3. **Data-Ready Check**  
   - Check if **bit 0 (LSB)** of the status byte is set (`status & 0x1 != 0`).  
   - If **not set**, return `-1` without calling `read()`.  
   - If **set**, proceed.

4. **Data Read**  
   - Invoke `read()` **once** to obtain the received byte.  
   - Cast/return the byte as a nonnegative `i32` (i.e., `as i32` from `u8`).

---

### **2. Signature & Contract**

```rust
pub fn uartgetc(
    present: bool,
    status: impl FnOnce() -> u8,
    read: impl FnOnce() -> u8,
) -> i32
```

- **Inputs**:  
  - `present`: `bool` (1-bit C `int` → Rust `bool`).  
  - `status`, `read`: `FnOnce()` closures taking no args, returning `u8`.  
    - *Implementation note*: these closures may perform direct port I/O (e.g., `inb`) and must be side-effectful.

- **Output**: `i32` (x86 kernel convention: `-1` for error/no data, `0..=255` for valid byte).

- **Integer Widths & Types**:  
  - All UART hardware registers are 8-bit (`u8`).  
  - Return type `i32` matches xv6’s `int` (signed 32-bit).

---

### **3. Ownership & Safety Rules**

- **No allocation**, no heap use.  
- Closures **must not be called more than once** (enforced by `FnOnce`).  
- `present` is *trusted* (no bounds check needed).  
- `status()` and `read()` may be unsafe in actual hardware access—**but their safety is the caller’s responsibility** (per xv6 pattern: `inb` is `unsafe` in Rust, but the closure hides this).  
- **No UB risk** in safe Rust if closures are `unsafe`-externally-verified (e.g., only used in `unsafe` context elsewhere).

---

### **4. Edge Cases to Check**

| Case | Behavior | Check Required |
|------|----------|----------------|
| `present == false` | Return `-1` *without* calling closures | ✅ Early return |
| `present == true`, but `status & 0x1 == 0` | Return `-1` *without* calling `read` | ✅ Branch after `status()` |
| `present == true`, `status & 0x1 != 0` | Call `read()` once and return `read() as i32` | ✅ Ensure exactly one `read()` call |
| Closures panic or panic on drop | — | ❌ Not required to handle (xv6 kernel assumes abort-on-panic) |
| `status()`/`read()` return non- UART status/data | — | Not checked; caller contract |

> **Note**: xv6’s original `uartgetc()` often omits explicit `present` and checks `LSR` in-line. Here, `present` is passed explicitly for abstraction.

---

### **5. Responsibilities**

| Responsibility | Location |
|----------------|----------|
| **Detecting UART absence** | `present` parameter (kernel adapter or probe) |
| **Calling hardware I/O** | Inside `status()` and `read()` closures (caller-provided) |
| **Bitmasking `0x1`** | `uartgetc` function body |
| **Guarding extra I/O reads** | `uartgetc` ensures `read()` is called *only* when `status & 0x1` |
| **Return type conversion (`u8` → `i32`)** | `uartgetc` (`as i32`) |
| **Handling panic/unwind** | Not required (assume `no_std` + `panic = abort`) |

---

### **6. Typed Skeleton (Body Left for Pass 2)**

```rust
pub fn uartgetc(
    present: bool,
    status: impl FnOnce() -> u8,
    read: impl FnOnce() -> u8,
) -> i32 {
    // TODO: implement control flow per above spec
    // - return -1 early if !present
    // - call status() and test bit 0
    // - return -1 if not ready
    // - otherwise call read() and return as i32
}
```

--- 

✅ *Ready for second-pass implementation.*
