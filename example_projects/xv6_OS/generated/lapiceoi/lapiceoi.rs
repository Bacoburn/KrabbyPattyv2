pub fn lapiceoi(present: bool, acknowledge: impl FnOnce()) {
    if present {
        acknowledge();
    }
}
