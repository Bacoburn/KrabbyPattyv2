/// Sequence the console bring-up effects required by the xv6 x86 kernel.
///
/// Effects, in strict order, exactly once each:
///   1. `init_lock()`       — acquire/initialize the console spinlock.
///   2. `register_device()` — publish the console device dispatch entries.
///   3. `enable_locking()`  — mark the console as locked.
///   4. `enable_irq(1, 0)`  — route IRQ line 1 (keyboard) to CPU 0.
///
/// The function performs no other observable behavior: no memory access, no
/// hardware access, no error path.
pub fn consoleinit(
    init_lock: impl FnOnce(),
    register_device: impl FnOnce(),
    enable_locking: impl FnOnce(),
    enable_irq: impl FnOnce(i32, i32),
) {
    // Step 1: initialize the console spinlock.
    init_lock();

    // Step 2: publish the console device dispatch entries.
    register_device();

    // Step 3: mark the console as locked.
    enable_locking();

    // Step 4: route IRQ line 1 (keyboard) to CPU 0.
    enable_irq(1, 0);
}
