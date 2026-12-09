/// Per-CPU multiprocessor startup entry point.
///
/// Drives three initialization callbacks in the required order:
/// 1. Page-table switch (so this CPU sees its own address space).
/// 2. Segment/TSS setup (so segment registers are valid on this AP).
/// 3. Local APIC initialization (so interrupts can be received).
///
/// After this function returns the caller (kernel adapter) is
/// responsible for continuing into the common entry path.
pub fn mpenter(
    switch_page_table: impl FnOnce(),
    init_segments: impl FnOnce(),
    init_lapic: impl FnOnce(),
) {
    switch_page_table();
    init_segments();
    init_lapic();
}
