Here is the **Translation Brief #1: `iput` & `release_inode_ref`** for the xv6 x86 kernel, designed for a precise C→Rust translation while preserving concurrency semantics and behavior.

---

### **Numbered Translation Brief**

1. **Function Goals & High-Level Flow**  
   - `iput(valid, nlink, references, reclaim)` corresponds to the core logic of C’s `iput(struct inode *ip)` *before* the final `ip->ref--` decrement.  
   - `release_inode_ref(ref_count)` handles the *final* decrement `ip->ref--` and return `ref_count - 1`.  
   - **Crucial**: The C kernel holds the *sleep lock* (`ip->lock`) when `iput` is called and re-acquires the *cache spin lock* (`icache.lock`) *after* releasing the sleep lock, before calling `release_inode_ref`.  
   - **This implies**: The `iput` Rust function must *not* manage locking at all; it only models *control flow and state transitions* under the assumption that `icache.lock` is held *outside* when `references` is invoked, and `ip->lock` was held *before* `iput` was called.

2. **Preconditions & Invariants**  
   - `ip->lock` (sleep lock) is held by caller when `iput` is invoked.  
   - When `references()` is invoked, `icache.lock` (spin lock) is held.  
   - After `iput` returns, `ip->lock` is released and `icache.lock` is re-acquired before `release_inode_ref` is called.  
   - `references()` must be called *at most once*, only when `valid && nlink == 0`.  
   - `reclaim()` must be called *at most once*, only if `valid && nlink == 0 && references() == 1`.  
   - `ip->ref` is never negative; underflow is prevented by caller (or must be checked).

3. **Control-Flow Steps in `iput`**  
   | Step | Condition | Action |
   |------|-----------|--------|
   | 1 | `!valid || nlink != 0` | **Return immediately** (no callbacks invoked). |
   | 2 | `valid && nlink == 0` | Proceed. |
   | 3 | Acquire `icache.lock` *outside* (guaranteed). | Call `references()` *once*. |
   | 4 | Evaluate snapshot `r = references()`. | |
   | 5 | If `r == 1` | Call `reclaim()` *once*. |
   | 6 | Return (do *not* perform `ip->ref--`; defer to `release_inode_ref`). |

4. **Rust Signatures & Constraints**  

   ```rust
   /// Public API: models the *pre-decrement* phase of `iput`.
   ///
   /// - `valid`: whether inode is valid (`ip->valid`)
   /// - `nlink`: number of hard links (`ip->nlink`)
   /// - `references`: closure invoked exactly once to snapshot reference count under icache.lock
   /// - `reclaim`: closure invoked exactly once if refcount snapshot == 1; performs truncate, zero-type, update, and invalidate
   pub fn iput(
       valid: bool,
       nlink: i16,
       references: impl FnOnce() -> i32,
       reclaim: impl FnOnce(),
   );

   /// Public API: models the final `ip->ref--` (post-sleep-lock release, pre-lock re-acquisition).
   ///
   /// - `ref_count`: the reference count *before* decrement (i.e., last observed or latest known value)
   /// - Returns: ref_count - 1 (to allow transition to zero on last put)
   pub fn release_inode_ref(ref_count: i32) -> i32;
   ```

5. **Exact Types, Widths & Bounds**  
   - `valid`: `bool` (C `int`, but used as 0/1).  
   - `nlink`: `i16` (C `short`, matches inode.nlink).  
   - `references()`: returns `i32` (C `int`, matches inode.ref; max practical size < 2³¹).  
   - `ref_count`: `i32`, must be ≥ 1 on entry (caller ensures non-zero).  
   - *No runtime overflow/underflow checks* on `ref_count - 1` — caller must ensure `ref_count ≥ 1`.  
   - `reclaim()` returns `()` (C `void`).

6. **Ownership & Lifecycle Rules**  
   - `references` and `reclaim` closures are `FnOnce()` (consumed exactly once if invoked).  
   - `iput` does *not* own or manipulate the inode structure — it receives *only* the necessary scalar state and callbacks.  
   - The caller (kernel adapter) owns:  
     - sleep lock (`ip->lock`) acquire/release  
     - cache spin lock (`icache.lock`) acquire/release  
     - the `inode` object itself (e.g., mutation after `reclaim()`).  
   - `release_inode_ref` must not mutate the inode — only compute `ref_count - 1`.

7. **Edge Cases & Sanity Checks**  
   - If `valid == false` or `nlink != 0`: return *without* invoking `references` or `reclaim`.  
   - If `valid && nlink == 0`:  
     - `references()` is invoked **once**, and its result is used *only once*.  
     - `reclaim()` is invoked **iff** `references() == 1`.  
     - `references()` result may differ from current `ref_count` in `release_inode_ref` — this is *intentional* (e.g., concurrent puts).  
   - **Do not assume `references()` ≤ current ref count** — it’s a snapshot at lock time.

8. **Responsibility Split**  
   | Responsibility | `iput` (function) | `iput` (adapter) |
   |----------------|-------------------|------------------|
   | Acquire `icache.lock` | ❌ (preconditions guarantee it) | ✅ |
   | Invoke `references()` under lock | ✅ (via closure) | ✅ (ensure lock held) |
   | Invoke `reclaim()` (if r==1) | ✅ (via closure) | ✅ (must hold *both* locks during reclaim) |
   | Release `ip->lock` | ❌ | ✅ |
   | Re-acquire `icache.lock` | ❌ | ✅ |
   | Call `release_inode_ref(ref)` | ❌ | ✅ |
   | Update `ip->ref` (in-memory) | ❌ | ✅ (via caller code) |

9. **Typed Skeleton (to be filled in second pass)**  
   ```rust
   pub fn iput(
       valid: bool,
       nlink: i16,
       references: impl FnOnce() -> i32,
       reclaim: impl FnOnce(),
   ) {
       // TODO: implement control flow per brief
   }

   pub fn release_inode_ref(ref_count: i32) -> i32 {
       // TODO: return ref_count - 1
   }
   ```

10. **C Contract Mapping Summary**  
   - `ip->valid && ip->nlink == 0` → `valid && nlink == 0`  
   - `r = ip->ref` (under `icache.lock`) → `references()`  
   - `if (r == 1)` → `if snapshot == 1`  
   - `itrunc`, `type=0`, `iupdate`, `valid=0` → `reclaim()`  
   - Final `ip->ref--` → `release_inode_ref(ref_count)` returning `ref_count - 1`

---

Ready for **Translation Brief #2**, where the typed skeleton body is implemented.
