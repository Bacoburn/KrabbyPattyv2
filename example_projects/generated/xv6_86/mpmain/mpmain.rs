pub fn mpmain(
    announce: impl FnOnce(),
    load_idt: impl FnOnce(),
    mark_started: impl FnOnce(),
) {
    announce();
    load_idt();
    mark_started();
}
