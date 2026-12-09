pub fn uartintr<T>(getter: T, dispatch: impl FnOnce(T)) {
    dispatch(getter)
}
