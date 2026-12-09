**Translation Brief: `syscall` Function (C-to-Rust)**  
*Target: xv6 x86 kernel syscall dispatch logic, adapted to Rust semantics*

---

### 1. **Control-Flow Steps**  
The Rust function must reproduce the following C behavior exactly:  
1. **Input validation**  
   - If `number <= 0`, return `None`.  
   - If `number >= slots`, return `None`.  
   *(No call to `present` in either case.)*  
2. **Index check**  
   - If `present(number)` returns `false`, return `None`.  
3. **Valid dispatch**  
   - If `present(number)` returns `true`, return `Some(number)`.

> ✅ **Key invariant**: `present` is called **at most once**, only when `0 < number < slots`.

---

### 2. **Function Signature & Contract**

```rust
pub fn syscall(
    number: i32,
    slots: usize,
    present: impl FnOnce(usize) -> bool,
) -> Option<usize>
```

| Parameter | Type      | Role & Constraints |
|-----------|-----------|--------------------|
| `number`  | `i32`     | Syscall number (C: `int`); must be compared as signed before cast to `usize`. |
| `slots`   | `usize`   | Upper bound (exclusive) on syscall index (C: `int NSYSYS`); guaranteed ≥ 0. |
| `present` | `impl FnOnce(usize) -> bool` | Predicate to validate if syscall `number` is supported. Called *once* with `number as usize`. |

**Return Type**  
- `Option<usize>`:  
  - `Some(n)` iff `0 < n < slots` and `present(n as usize) == true`.  
  - `None` otherwise.

**Integer Widths & Casting**  
- `number` cast to `usize` **only after** `number > 0` check (avoids UB on negative values).  
- `slots` is `usize`, but must be interpreted as an exclusive upper bound.

**Ownership & Borrowing**  
- `present` consumes its captured state exactly once (`FnOnce`).  
- No mutable state mutation outside `present`’s body.  
- No heap allocation.

---

### 3. **Edge Cases to Handle Explicitly**

| Case | Expected Behavior | C Origin |
|------|-------------------|----------|
| `number == 0` | Return `None` | `if (num <= 0)` |
| `number < 0`  | Return `None` | e.g., `-1`, `-100` |
| `number == slots` | Return `None` (index out-of-bounds) | C: `if (num < 0 || num >= NSYSCALLS)` |
| `number > slots` | Return `None` | Same as above |
| `present(number as usize)` → `false` | Return `None` | C: checks `syscalls[num] != 0` or similar validity predicate |
| `present(number as usize)` → `true` | Return `Some(number as usize)` | C: returns index or continues to handler |

> ⚠️ **Critical**: Never call `present` for invalid `number` ranges.

---

### 4. **Responsibility Split**

| Component | Responsibility |
|-----------|----------------|
| **Generated `syscall` function** | • Input validation (`number`, `slots`) <br> • Conditional call to `present` <br> • Return `Option<usize>` per contract |
| **Kernel adapter** (caller) | • Supply `present` (e.g., checks dispatch table, handles trap frame, etc.) <br> • Interpret `Some(n)` as syscall index to dispatch <br> • Handle return value (e.g., write to `eax` in trap frame) |

> ✅ `syscall` is *pure logic*—it does **not** access global state, modify registers, or invoke syscalls.

---

### 5. Typed Skeleton (Body Omitted)

```rust
pub fn syscall(
    number: i32,
    slots: usize,
    present: impl FnOnce(usize) -> bool,
) -> Option<usize> {
    // Step 1: Reject non-positive numbers
    // Step 2: Reject indices >= slots
    // Step 3: Cast number to usize safely
    // Step 4: Invoke present() only if valid
    // Step 5: Return Option<usize> per logic
    // TODO: implement
}
```

---

**Next Pass**: Implement the body using the above constraints.
