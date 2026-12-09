pub fn kbdintr<T>(getter: T, dispatch: impl FnOnce(T)) {
    dispatch(getter);
}
