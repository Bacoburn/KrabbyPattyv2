pub fn panic(
    disable_interrupts: impl FnOnce(),
    disable_console_locking: impl FnOnce(),
    print_message: impl FnOnce(),
    capture_stack: impl FnOnce() -> [u32; 10],
    mut print_pc: impl FnMut(u32),
    freeze_console: impl FnOnce(),
) {
    disable_interrupts();
    disable_console_locking();
    print_message();
    let stack = capture_stack();
    for pc in stack {
        print_pc(pc);
    }
    freeze_console();
}
