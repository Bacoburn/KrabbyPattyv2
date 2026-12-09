**Translation Brief #1: `ilock` and `decode_inode` (xv6 inode locking + decoding)**  
*Target: Small, sound, idiomatic Rust kernel fragment — no unsafe in public API, but unsafe internals allowed under strict isolation.*

---

### 1. **Function: `ilock<T>(valid: bool, reload: impl FnOnce() -> T) -> Option<T>`**

#### **Purpose**  
*Replicate the conditional loading behavior of xv6’s `ilock` when the inode is invalid (`ip->valid == 0`).*  
- **If `valid == true`**: skip reload, return `None`.  
- **If `valid == false`**: call `reload()` exactly once, wrap result in `Some`, and return it.  
- **Critical invariant**: The caller (Rust-side kernel adapter) *already holds the inode sleep lock* before calling `ilock`. Lock release is handled *after* the Rust function returns.

#### **Behavior to Preserve from C**
| C construct | Rust Equivalent Requirement |
|-------------|-----------------------------|
| `if(ip->valid == 0)` branch | Trigger only when `valid == false`. |
| `reload()` → read disk buffer, populate inode fields, release buffer, set `ip->valid = 1` | `reload()` must *do the full inode reload*, including I/O and validation. |
| Panic on `ip->type == 0` *after* reload | `reload()` must panic (via `panic!()` or equivalent) if decoded `type == 0`. |
| `ip->type`, etc., written *in place* into a cached inode | `reload()` must return *enough data to update* the inode record (not update in-place itself). |
| Buffer is released *before* `ip->valid = 1` is set | `reload()` must release the disk buffer *before* marking inode valid (handled by `reload` internally). |

#### **Rust Signature**
```rust
pub fn ilock<T>(valid: bool, reload: impl FnOnce() -> T) -> Option<T>
```

- **Ownership & Bounds**:
  - `T`: opaque, unaliased result of reloading the inode (e.g., `(i16, i16, i16, i16, u32, [u32; 13])`).
  - `reload`: `FnOnce()` — consumed exactly once, never cloned or called again.
  - `valid`: `bool` — corresponds to C `ip->valid`.
- **Safety**:
  - Must **not** panic inside `ilock` *unless* `reload()` panics.
  - `reload()` must panic on `type == 0` (matching C’s `panic("ilock: no type")`).
- **Responsibility Split**:
  - ✅ *`ilock` (this function)*: conditional invocation, return control to caller.
  - ✅ *`reload()` (caller-provided)*: read disk, decode, validate (`type != 0`), release buffer, *return decoded inode state*.

---

### 2. **Function: `decode_inode(record: &[u8; 64]) -> (i16, i16, i16, i16, u32, [u32; 13])`**

#### **Purpose**  
*Decode a raw 64-byte `struct dinode` from disk (little-endian) into Rust-native typed fields.*

#### **Layout (bytes, little-endian)**
| Offset | Size | Field      | Type | Semantics |
|--------|------|------------|------|-----------|
| 0      | 2    | `type`     | i16  | `D_*` type (zero = invalid) |
| 2      | 2    | `major`    | i16  | device major number |
| 4      | 2    | `minor`    | i16  | device minor number |
| 6      | 2    | `nlink`    | i16  | link count |
| 8      | 4    | `size`     | u32  | file size in bytes |
| 12     | 52   | `addrs[0..13]` | u32 | direct (0..11) + indirect (12) block pointers |

#### **C Behavior to Preserve**
| C construct | Rust Requirement |
|-------------|------------------|
| `memmove(ip->addrs, dip->addrs, sizeof(ip->addrs))` | Copy all 13 `u32`s. |
| `ip->type = dip->type` | Preserve signed `i16`, including negative (if any, though not expected). |
| `if(ip->type == 0) panic(...)` | Handled *after* decode (by caller or in `reload`). Here, zero is valid to return. |
| Reads from `dip->addrs[0]` to `dip->addrs[12]` | In order, no skips. |

#### **Rust Signature**
```rust
pub fn decode_inode(record: &[u8; 64]) -> (i16, i16, i16, i16, u32, [u32; 13])
```

- **Bounds & Safety**:
  - Input slice is **guaranteed exactly 64 bytes** (from C’s fixed-size `struct dinode`).
  - All reads are within bounds: offsets `0..64` → safe with `get_unchecked` or `copy_from_slice`.
  - Use `LittleEndian` (e.g., `u32::from_le_bytes`), or `std::convert::TryFrom` with manual `u16::from_le_bytes` → cast to `i16`.
- **Integer widths**:
  - `type`, `major`, `minor`, `nlink`: **16-bit signed**, little-endian (`i16`).
  - `size`, `addrs[*]`: **32-bit unsigned**, little-endian (`u32`).
- **Return order** (exact):
  ```rust
  (type, major, minor, nlink, size, addrs)
  ```
  where `addrs` is `[u32; 13]`, indexed `[0..12]`.

- **Edge Cases**:
  - `type == 0`: *must not* panic here — C panics *after* decode, when updating the inode.
  - Uninitialized/incomplete buffers: **C guarantees `record` is valid and 64 bytes** (from `bread` + buffer alignment). Rust may assume alignment and length.

#### **Implementation Skeleton (unsafe allowed, but isolated)**  
```rust
use core::convert::TryInto;

pub fn decode_inode(record: &[u8; 64]) -> (i16, i16, i16, i16, u32, [u32; 13]) {
    // Extract i16 fields safely (little-endian)
    let type_ = i16::from_le_bytes(record[0..2].try_into().unwrap());
    let major = i16::from_le_bytes(record[2..4].try_into().unwrap());
    let minor = i16::from_le_bytes(record[4..6].try_into().unwrap());
    let nlink = i16::from_le_bytes(record[6..8].try_into().unwrap());

    // Extract u32 size
    let size = u32::from_le_bytes(record[8..12].try_into().unwrap());

    // Extract 13 u32 addrs
    let mut addrs = [0u32; 13];
    for i in 0..13 {
        let offset = 12 + i * 4;
        addrs[i] = u32::from_le_bytes(record[offset..offset+4].try_into().unwrap());
    }

    (type_, major, minor, nlink, size, addrs)
}
```

> ⚠️ **Note**: Use `unsafe` if `try_into()` is too heavy (e.g., in `no_std` kernel), but prefer safe code. xv6 uses no heap, but Rust may use `TryFrom` if `no_std` + `core` enabled.

---

### 3. **Pinned Invariants & Contract**

| Requirement | Where Enforced |
|-------------|----------------|
| C holds inode lock on `ilock` entry/exit | Rust caller must ensure `acquiresleep` before `ilock`, `releasesleep` after. |
| `reload()` is called **at most once** | Enforced by `FnOnce()` and control flow. |
| `valid == true` → `reload()` *not* called | Enforced by `if valid { None } else { ... }`. |
| `reload()` must panic if `type == 0` | Not enforced by `decode_inode`; *enforced by caller* (via `panic!()` if decoded `type == 0`). |
| Disk buffer released *before* inode marked valid | Handled inside `reload()` (e.g., `brelse` before setting `ip->valid = 1`). |
| All fields decoded in order, signed/unsigned preserved | Verified by spec + tests. |

---

### 4. **Skeleton for `ilock` (body to implement in pass 2)**  
```rust
pub fn ilock<T>(valid: bool, reload: impl FnOnce() -> T) -> Option<T> {
    // TODO: Implement conditional logic.
    // - Return None immediately if valid.
    // - Otherwise, call reload() once and wrap in Some.
    // - Do not catch panics — let panic!() propagate if type == 0.
    unimplemented!()
}
```

> ✅ **Adapter responsibilities** (outside these functions):  
> - Acquire/release inode sleep lock.  
> - Provide `reload()` that: reads disk buffer, calls `decode_inode`, validates `type != 0`, releases buffer, and returns decoded data.  
> - Store returned `T` into inode struct fields.  
> - Mark inode valid *after* successful reload.

Let me know when you're ready for **Pass 2**, where I’ll implement the bodies of `ilock` and (optionally) unit tests for `decode_inode`.
