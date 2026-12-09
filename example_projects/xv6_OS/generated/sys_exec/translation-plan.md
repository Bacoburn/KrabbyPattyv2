**Translation Brief: `sys_exec` (C → Rust)**  
*Goal: Faithfully translate C semantics into safe Rust with explicit control flow, bounds, and ownership.*

---

### 1. **C Behavior to Preserve**
- `base` is a user-space `u32` address (page-aligned, or at least assumed valid by caller).
- `slots` is a non-negative `usize` (max number of `argv` entries including terminator).
- Walk pointer-sized words (`u32`) from `base`, incrementing by 4 each time (x86 32-bit).
- Stop *immediately* on any failure to fetch or store.
- Must store the terminator (`0`) — if found, succeed and return `true`.
- If `slots == 0`, do *nothing* (no fetch/store), return `false` (no terminator can be stored).
- If `slots > 0` but no `0` word is found in the first `slots` fetches, return `false`.
- *No pointer aliasing or mutation* of `fetch_word`/`store` beyond their closures.
- No heap allocation or unsafe code in the *generated function body* (unless explicitly allowed via `unsafe` wrapper).

---

### 2. **Rust Signature & Contract**
```rust
pub fn sys_exec(
    base: u32,
    slots: usize,
    mut fetch_word: impl FnMut(u32) -> Option<u32>,
    mut store: impl FnMut(usize, u32) -> bool,
) -> bool
```
- `base`: `u32` (user address, no wrapping assumed beyond arithmetic).
- `slots`: `usize` (non-negative; `usize::MAX` would be absurd but not forbidden).
- `fetch_word(addr)`: Returns `Some(word)` if address is readable and word can be fetched; `None` on fault.
- `store(i, word)`: Stores `word` at `argv[i]`, returns `true` on success, `false` on failure (e.g., write fault).
- All `usize` indices are 0-based, monotonically increasing.
- All integer widths: `u32` for addresses/words; `usize` for index.

---

### 3. **Control-Flow Steps (Numbered)**
1. **Early-exit on zero slots**  
   If `slots == 0`, immediately return `false`.  
   *No callback invocation.*

2. **Loop over indices `0..slots`**  
   For each index `i`:
   - Compute word address: `addr = base.wrapping_add(4 * i as u32)`  
     *(Note: `4 * i as u32` may overflow on 32-bit `u32`, so use `wrapping_add` and clamp `i` if needed — but caller must ensure `i*4 < 2^32`; in practice `slots << 12` ≤ page size.)*  
   - **Fetch**: `fetch_word(addr)`.  
     - If `None` → return `false`.
   - Let `word = fetched_value`.  
   - **Store**: `store(i, word)`.  
     - If `store` returns `false` → return `false`.
   - **Check terminator**: if `word == 0` → return `true`.

3. **Exhausted slots without terminator**  
   After the loop, if no `0` word was stored → return `false`.

---

### 4. **Bounds & Safety Constraints**
- `i` never exceeds `slots - 1`; `store(i, _)` is only called for `0 ≤ i < slots`.
- `4 * i as u32` must not overflow for `i < slots`; caller must guarantee `slots ≤ (2^32)/4 = 2^30`.  
  *(In practice `slots` is small, e.g., ≤ 256.)*  
  **Edge case**: If `slots > 2^30`, `4 * i as u32` overflows → wrap (per `wrapping_add`).  
  *Optional mitigation*: clamp `slots` to `2usize.pow(30)` at entry — **not required** unless spec says so.  
  → For now, assume caller ensures `slots * 4` fits in `u32`.

---

### 5. **Ownership & Closures**
- `fetch_word` and `store` are mutable (`mut`) because they may carry internal state (e.g., page cache, counters).  
- No mutation of `base`, `slots`, or closure arguments outside their closures.  
- No borrowing across calls (closures may be called re-entrantly — but unlikely here).

---

### 6. ** responsibilities split**
| Responsibility | Kernel adapter (pre/post) | Generated `sys_exec` |
|----------------|---------------------------|----------------------|
| Validate `base` (e.g., user permission, mapping) | ✅ Before calling `sys_exec` | — |
| Interpret C strings (not just `argv` array) | ✅ After `sys_exec` succeeds | — |
| Run `exec` system call on success | ✅ After returning `true` | — |
| Memory fault handling (via `fetch_word`/`store`) | ✅ Embedded in callbacks | — |
| Index bounds, zero terminator logic, loop termination | ✅ In `sys_exec` | ✅ |
| Error reporting (`true`/`false` only) | ✅ Via return value | ✅ |

---

### 7. **Edge Cases to Check in Implementation**
- `slots == 0` → return `false` (no terminator possible).
- `fetch_word` returns `None` on *first* iteration → return `false`.
- `store` returns `false` on any iteration → return `false`.
- `word == 0` on *first* iteration (`argv[0]` is `NULL`) → return `true`.
- `slots == 1`, `fetch_word(base)` yields `0` → store `0`, return `true`.
- `slots == 1`, `fetch_word(base)` yields non-zero, then `fetch_word(base+4)` not attempted (only one fetch).
- `base + 4*i` wraps to `0` → `fetch_word(0)` may fail (depends on mapping), return `false`.

---

### 8. **Typed Skeleton (Body Left for Second Pass)**
```rust
pub fn sys_exec(
    base: u32,
    slots: usize,
    mut fetch_word: impl FnMut(u32) -> Option<u32>,
    mut store: impl FnMut(usize, u32) -> bool,
) -> bool {
    // TODO: Step 1: Handle slots == 0
    // TODO: Step 2: Loop from i = 0 to slots-1
    //   - compute addr = base.wrapping_add(4u32.wrapping_mul(i as u32))
    //   - fetch: if fetch_word(addr) is None, return false
    //   - store: if store(i, word) is false, return false
    //   - if word == 0, return true
    // TODO: Step 3: After loop, return false
    unimplemented!()
}
```
