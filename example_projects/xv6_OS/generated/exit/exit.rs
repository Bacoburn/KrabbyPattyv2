/// Computes reparenting and init-wake actions for a process exiting.
/// Must be called while holding the process-table lock.
///
/// Returns `(reparent, wake_init)` — flags telling the caller what to do next.
pub fn exit(is_child: bool, zombie: bool) -> (bool, bool) {
    let reparent = is_child;
    let wake_init = is_child && zombie;
    (reparent, wake_init)
}
