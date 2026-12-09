pub fn sched(
    holds_table: bool,
    depth: impl FnOnce() -> i32,
    running: impl FnOnce() -> bool,
    interrupts: impl FnOnce() -> bool,
) -> i32 {
    if !holds_table {
        return 1;
    }
    
    let d = depth();
    if d != 1 {
        return 2;
    }
    
    if running() {
        return 3;
    }
    
    if interrupts() {
        return 4;
    }
    
    0
}
