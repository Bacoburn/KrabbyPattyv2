use super::kernel_inode_io::require;

#[path = "holding.rs"]
#[forbid(unsafe_code)]
mod generated_holding;

#[cfg(xv6_rust_pushcli)]
#[path = "pushcli.rs"]
#[forbid(unsafe_code)]
mod generated_pushcli;

#[cfg(xv6_rust_popcli)]
#[path = "popcli.rs"]
#[forbid(unsafe_code)]
mod generated_popcli;

#[cfg(xv6_rust_holdingsleep)]
#[path = "holdingsleep.rs"]
#[forbid(unsafe_code)]
mod generated_holdingsleep;

#[cfg(xv6_rust_acquiresleep)]
#[path = "acquiresleep.rs"]
#[forbid(unsafe_code)]
mod generated_acquiresleep;

#[cfg(xv6_rust_releasesleep)]
#[path = "releasesleep.rs"]
#[forbid(unsafe_code)]
mod generated_releasesleep;

extern "C" {
    fn xv6_spin_current_owner(lock: *const core::ffi::c_void) -> i32;
}

/// # Safety
/// The lock points to a live C spinlock and interrupts are disabled.
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_holding(lock: *const core::ffi::c_void, locked: u32) -> i32 {
    i32::from(generated_holding::holding(locked != 0, || unsafe {
        xv6_spin_current_owner(lock) != 0
    }))
}

/// # Safety
/// The outputs refer to the current CPU's disjoint counters with interrupts disabled.
#[cfg(xv6_rust_pushcli)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_pushcli(depth: *mut i32, saved: *mut i32, previous: i32) {
    let (new_depth, new_saved) =
        generated_pushcli::pushcli(unsafe { *depth }, unsafe { *saved }, previous);
    unsafe {
        *saved = new_saved;
        *depth = new_depth;
    }
}

/// # Safety
/// Depth points to the current CPU's live counter with interrupts disabled.
#[cfg(xv6_rust_popcli)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_popcli(depth: *mut i32, saved: i32) -> i32 {
    let Some((remaining, enable)) = generated_popcli::popcli(unsafe { *depth }, saved) else {
        return -1;
    };
    unsafe { *depth = remaining };
    i32::from(enable)
}

#[cfg(xv6_rust_holdingsleep)]
extern "C" {
    fn xv6_sleep_current_pid() -> i32;
}

#[cfg(xv6_rust_holdingsleep)]
#[no_mangle]
pub extern "C" fn xv6_rust_holdingsleep(locked: u32, owner: i32) -> i32 {
    i32::from(generated_holdingsleep::holdingsleep(
        locked != 0,
        owner,
        || unsafe { xv6_sleep_current_pid() },
    ))
}

#[cfg(xv6_rust_acquiresleep)]
#[no_mangle]
pub extern "C" fn xv6_rust_acquiresleep(locked: u32) -> i32 {
    generated_acquiresleep::acquiresleep(locked != 0, || unsafe { xv6_sleep_current_pid() })
        .unwrap_or(-1)
}

/// # Safety
/// The disjoint outputs are the lock's live state and owner under its spinlock.
#[cfg(xv6_rust_releasesleep)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_releasesleep(locked: *mut u32, owner: *mut i32) {
    let (new_locked, new_owner) = generated_releasesleep::releasesleep();
    unsafe {
        *locked = u32::from(new_locked);
        *owner = new_owner;
    }
}

#[no_mangle]
pub extern "C" fn xv6_rust_holding_test() {
    use generated_holding::holding;

    let failure = c"holding check: look up ownership only when the spinlock is locked";
    require(
        !holding(false, || {
            require(false, failure);
            true
        }),
        failure,
    );
    let mut checked = false;
    let owned = holding(true, || {
        checked = true;
        true
    });
    require(owned && checked && !holding(true, || false), failure);
}

#[cfg(xv6_rust_pushcli)]
#[no_mangle]
pub extern "C" fn xv6_rust_pushcli_test() {
    use generated_pushcli::pushcli;

    require(
        pushcli(0, 0, 512) == (1, 512)
            && pushcli(0, 512, 0) == (1, 0)
            && pushcli(1, 512, 0) == (2, 512)
            && pushcli(2, 0, 512) == (3, 0),
        c"pushcli check: increment depth and save flags only at the outermost disable",
    );
}

#[cfg(xv6_rust_popcli)]
#[no_mangle]
pub extern "C" fn xv6_rust_popcli_test() {
    use generated_popcli::popcli;

    require(
        popcli(0, 512).is_none()
            && popcli(-1, 0).is_none()
            && popcli(1, 0) == Some((0, false))
            && popcli(1, 512) == Some((0, true))
            && popcli(2, 512) == Some((1, false)),
        c"popcli check: reject underflow and restore interrupts only on the final pop",
    );
}

#[cfg(xv6_rust_holdingsleep)]
#[no_mangle]
pub extern "C" fn xv6_rust_holdingsleep_test() {
    use generated_holdingsleep::holdingsleep;

    let failure = c"holdingsleep check: compare process ownership only while locked";
    require(
        !holdingsleep(false, 7, || {
            require(false, failure);
            7
        }) && holdingsleep(true, 7, || 7)
            && !holdingsleep(true, 7, || 8),
        failure,
    );
}

#[cfg(xv6_rust_acquiresleep)]
#[no_mangle]
pub extern "C" fn xv6_rust_acquiresleep_test() {
    use generated_acquiresleep::acquiresleep;

    let failure =
        c"acquiresleep check: wait for locked state and assign the current process on success";
    require(
        acquiresleep(true, || {
            require(false, failure);
            7
        })
        .is_none()
            && acquiresleep(false, || 7) == Some(7)
            && acquiresleep(false, || 8) == Some(8),
        failure,
    );
}

#[cfg(xv6_rust_releasesleep)]
#[no_mangle]
pub extern "C" fn xv6_rust_releasesleep_test() {
    require(
        generated_releasesleep::releasesleep() == (false, 0),
        c"releasesleep check: clear both locked state and owner",
    );
}
