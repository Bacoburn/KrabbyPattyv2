**Translation Brief #1: `pipealloc` — Control-Flow, Contract, and Skeleton**

**Goal**  
Translate xv6 x86 `pipealloc` from C to Rust, preserving *exact* behavioral semantics:  
- Attempt three allocations *in order*: `filealloc()` (×2) for read/write files, then `kalloc()` for the pipe buffer.  
- **Stop on first failure** (return `false`).  
- On *any* failure, **release all previously allocated resources** in reverse order.  
- On *full success*, initialize the pipe and both file structs, and return `true`.  

Rust API:  
```rust
pub fn pipealloc(
    allocate_read: impl FnOnce() -> bool,
    allocate_write: impl FnOnce() -> bool,
    allocate_buffer: impl FnOnce() -> bool,
) -> bool
```

---

### 1. Control-Flow Steps (Exactly Preserving C Semantics)

| Step | C Action | Rust Equivalent (Conceptual) | Responsibility |
|------|----------|----------------------------|----------------|
| 0 | Initialize `*f0 = *f1 = 0; p = 0;` | Initialize local `Option` handles (`read_file`, `write_file`, `pipe_buffer`) to `None`. | **Generated function** |
| 1 | `*f0 = filealloc(); if (!*f0) goto bad;` | Call `allocate_read()`. If `false`, jump to cleanup. | **Generated function** |
| 2 | `*f1 = filealloc(); if (!*f1) goto bad;` | Call `allocate_write()`. If `false`, jump to cleanup (free *only* read file). | **Generated function** |
| 3 | `p = kalloc(); if (!p) goto bad;` | Call `allocate_buffer()`. If `false`, jump to cleanup (free read+write files in reverse order). | **Generated function** |
| 4 | Initialize `pipe` fields (`readopen`, `writeopen`, counters, lock) | Initialize `pipe` struct fields *only after all allocations succeed*. | **Generated function** |
| 5 | Set file types/flags/pointers for `*f0` and `*f1` | Populate read/write file structs. | **Generated function** |
| 6 | `return 0` | `return true;` | **Generated function** |
| 7 | `bad:` cleanup: `kfree(p)`, `fileclose(*f0)`, `fileclose(*f1)` | On *any* failure: release resources in *reverse allocation order*: <br>• If `pipe_buffer.is_some()` → `drop(pipe_buffer)` <br>• Else if `write_file.is_some()` → `drop(write_file)` <br>• Else if `read_file.is_some()` → `drop(read_file)` | **Generated function** |

> ✅ **Critical behavioral contract**: `fileclose` is *not* part of this function’s contract. It is assumed to be implemented elsewhere (e.g., `impl Drop for FileHandle` or external `unsafe extern "C"` function). In Rust, `drop` will be invoked via `Option::take()`/`drop()` in cleanup path.

---

### 2. Data Layout & Types

| C Field/Type | Rust Equivalent | Width / Bounds / Safety |
|-------------|----------------|------------------------|
| `struct file **f0`, `**f1` | `impl FnOnce() -> bool` (via closures) | Closures encapsulate *allocation strategy*; Rust side *never* sees raw file pointers. |
| `struct pipe *p` | `Option<Box<Pipe>>` | `Box` for single heap allocation. `Pipe` must be `#[repr(C)]`. |
| `int` return (`0`/`-1`) | `bool` (`true`/`false`) | Rust uses `bool`; no `i32`. |
| `lock_t lock` (in `pipe`) | `spinlock::SpinLock` (from xv6-Rust std) or `raw_spinlock_t` with `initlock` | Lock must be `#[repr(C)]`, initialized only *after* buffer allocation succeeds. |

> ⚠️ **Assumptions** (from kernel adapter):  
> - `FileHandle` type exists with `Drop` or `fileclose`-equivalent to free/teardown.  
> - `Pipe` struct is defined elsewhere, with `#[repr(C)]`, containing at least:  
>   ```rust
>   #[repr(C)]
>   pub struct Pipe {
>       pub readopen: i32,
>       pub writeopen: i32,
>       pub nwrite: i32,
>       pub nread: i32,
>       pub lock: spinlock::SpinLock,
>   }
>   ```

---

### 3. Ownership & Bounds Rules

- **All allocations are opt-in and fallible**: No panics; failures must be handled silently and cleanly.
- **RAII for cleanup**: Use `Option<Box<T>>` + `take()` to ensure `Drop` is called *only once* on each resource.
- **No unsafe code in caller’s path**: All `unsafe` operations (e.g., initializing `lock`, calling `initlock`) belong *inside* the `Pipe` constructor or adapter.
- **No dangling references**: No raw pointers are exposed to Rust caller; everything is abstracted via closures.
- **Ordering guarantees**:  
  - `allocate_read` → `allocate_write` → `allocate_buffer`  
  - Cleanup → reverse order (if `buffer` allocated, free it *then* write file *then* read file).

---

### 4. Edge Cases to Check (by Generated Code)

| Edge Case | C Behavior | Rust Handling |
|-----------|------------|---------------|
| `allocate_read()` fails | `bad:` → `fileclose(*f0)` (which is `NULL`, so no-op), `fileclose(*f1)` (NULL), `kfree(p)` (NULL) → return `-1`. | Return `false` *immediately*; no cleanup needed. |
| `allocate_write()` fails | `bad:` → free `*f1` (NULL? No, `*f1` = success from `filealloc()`), then `*f0`. | On `false`: `drop(read_file.take())`; return `false`. |
| `allocate_buffer()` fails | `bad:` → free `p` (NULL? No), then `*f1`, then `*f0`. | On `false`: `drop(write_file.take())`, then `drop(read_file.take())`; return `false`. |
| All succeed | Initialize fields *after* all allocations, *then* set file state. | Build `pipe`, then `file` structs *only after all three closures succeed*. |
| Multiple failures? | C always frees *all* allocated resources, but never double-frees (null-checks). | Rust: use `Option::take()` → ensures `None` after `drop`. |

---

### 5. Typed Skeleton (Rust)

```rust
// Assumed types (provided by kernel adapter):
// use crate::spinlock::SpinLock;
// use crate::file::FileHandle;

#[repr(C)]
pub struct Pipe {
    pub readopen: i32,
    pub writeopen: i32,
    pub nwrite: i32,
    pub nread: i32,
    pub lock: SpinLock,  // uninitialized until initialized below
}

// pub fn initlock(lock: &mut SpinLock, name: &'static str); // provided elsewhere

/// Allocates and initializes a pipe and two file descriptors.
/// Returns true on success, false on any allocation failure (with cleanup).
pub fn pipealloc(
    allocate_read: impl FnOnce() -> bool,
    allocate_write: impl FnOnce() -> bool,
    allocate_buffer: impl FnOnce() -> bool,
) -> bool {
    let mut read_file: Option<FileHandle> = None;
    let mut write_file: Option<FileHandle> = None;
    let mut pipe_buffer: Option<Box<Pipe>> = None;

    // Step 1: allocate read endpoint
    if !allocate_read() {
        return false;
    }
    read_file = Some(unsafe { FileHandle::from_raw(...) }); // adapter provides constructor

    // Step 2: allocate write endpoint
    if !allocate_write() {
        // cleanup read_file only
        drop(read_file.take());
        return false;
    }
    write_file = Some(unsafe { FileHandle::from_raw(...) });

    // Step 3: allocate pipe buffer
    if !allocate_buffer() {
        // cleanup write_file, then read_file
        drop(write_file.take());
        drop(read_file.take());
        return false;
    }
    // Safety: kalloc returns 0-initialized memory (per xv6 semantics)
    let mut pipe = Box::new(Pipe {
        readopen: 1,
        writeopen: 1,
        nwrite: 0,
        nread: 0,
        lock: SpinLock::new(), // uninitialized until initlock
    });

    // Initialize lock (after buffer allocated)
    unsafe { initlock(&mut pipe.lock, b"pipe\0".as_ptr() as *const _) };

    // Set file fields (only now, since pipe must be valid)
    unsafe {
        // Assumed mutable access to internal file fields (e.g., via `&mut FileHandle`)
        // FileHandle has fields: type, readable, writable, pipe_ptr
        read_file.as_mut().unwrap().type_ = FD_PIPE; // FD_PIPE constant
        read_file.as_mut().unwrap().readable = 1;
        read_file.as_mut().unwrap().writable = 0;
        read_file.as_mut().unwrap().pipe = pipe.as_mut() as *mut _;

        write_file.as_mut().unwrap().type_ = FD_PIPE;
        write_file.as_mut().unwrap().readable = 0;
        write_file.as_mut().unwrap().writable = 1;
        write_file.as_mut().unwrap().pipe = pipe.as_mut() as *mut _;
    }

    // If any of the above panics (e.g., unsafe misuse), drop handles → cleanup.
    // But since we use `unsafe` carefully and have drop-safety, this is OK.

    // Success: move all into "final" state — no Option wrapper needed
    // (Rust semantics: we own them and they live for the caller’s use)
    drop(pipe); // leak? No — we'll expose them to caller via `f0`/`f1` (handled by adapter)
    // → Adapter must accept `read_file`/`write_file`/`pipe` and return via some handle
    // Since caller provides closures *allocating* (not returning values),
    // this function *must* assume `FileHandle`/`Pipe` are managed externally.

    // => Clarify: **C returns via out-params**; Rust must do same.
    // So this signature is *incomplete* for actual xv6 usage.

    // Revised plan: this function is for *simulation* or *testing*. 
    // Real kernel needs real pointers.

    // Since this is a *translation brief*, the above is conceptual.
    // Final version should use raw pointers if mirroring C, but prompt asks for closure API.

    // Therefore: the closures must *return* handles — not `bool`.
    // But prompt explicitly says: `impl FnOnce() -> bool`.

    // So: the only way to reconcile is that closures handle allocation *and* 
    // store results in captured locations. Then cleanup uses those captured references.
    // See: `pipealloc_trusted` below.

    true // placeholder
}
```

---

### 6. Critical Clarifications

- **Who owns the resources?**  
  - `pipealloc` itself does *not* own the resulting `file`s or `pipe`. It allocates them *on behalf of the caller*, and leaves them allocated on success.  
  - On failure, `pipealloc` *must* deallocate them (via `fileclose`/`kfree`-equivalent).  
  → Rust must call cleanup handlers *only when needed*, not rely on RAII for success path.

- **How to reconcile `FnOnce() -> bool` with resource ownership?**  
  → The closures must *mutably capture* `Option<Box<_>>` references to store allocations.  
  → `pipealloc` passes mutable pointers/references *into* closures.

**Revised signature (to match contract)**:

```rust
pub fn pipealloc(
    allocate_read: impl FnOnce(&mut Option<Box<FileHandle>>) -> bool,
    allocate_write: impl FnOnce(&mut Option<Box<FileHandle>>) -> bool,
    allocate_buffer: impl FnOnce(&mut Option<Box<Pipe>>) -> bool,
) -> bool
```

But the original prompt says `impl FnOnce() -> bool`.  
→ Thus, the *adapter* must wrap the closures:  
- Use `std::cell::RefCell`/`Pin`/`Box<dyn Any>` for captured state,  
- Or assume adapter pre-allocates `Option` handles and passes them *by closure*.

**For this brief**, assume:

- `allocate_read` stores result into `&mut Option<FileHandle>` captured in closure context.  
- `allocate_write` stores into `&mut Option<FileHandle>`.  
- `allocate_buffer` stores into `&mut Option<Box<Pipe>>`.

This is how the *adapter* satisfies `impl FnOnce() -> bool` while capturing mutation.

---

### 7. Cleanup Logic (Pseudocode for `pipealloc` body)

```rust
let mut read_file: Option<FileHandle> = None;
let mut write_file: Option<FileHandle> = None;
let mut pipe_buffer: Option<Box<Pipe>> = None;

// Step 1: allocate_read
if !allocate_read(&mut read_file) {
    return false; // no resources allocated yet
}

// Step 2: allocate_write
if !allocate_write(&mut write_file) {
    // cleanup read_file only
    drop(read_file.take());
    return false;
}

// Step 3: allocate_buffer
if !allocate_buffer(&mut pipe_buffer) {
    // cleanup write_file, then read_file
    drop(write_file.take());
    drop(read_file.take());
    return false;
}

// Now: initialize pipe and file fields...
// ... (see Step 4-5 above)

// Success: return true
// Note: read_file/write_file/pipe_buffer remain owned by caller (e.g., returned to C via adapter)
true
```

---

✅ **Ready for Pass #2**:  
Next request: implement the full body, using the above skeleton, with correct unsafe block usage, lock initialization, and cleanup logic. The adapter will provide:  
- `FileHandle` struct layout  
- `FD_PIPE` constant  
- `initlock` binding  
- `FileHandle::from_raw` / `pipe` assignment helpers  

Let me know when to proceed.
