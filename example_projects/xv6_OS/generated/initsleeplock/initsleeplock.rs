pub fn initsleeplock<T: Copy>(
    name: T,
    init_spinlock: impl FnOnce(),
    assign: impl FnOnce(T, u32, i32),
) {
    init_spinlock();
    assign(name, 0u32, 0i32);
}
