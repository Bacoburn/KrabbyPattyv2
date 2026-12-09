pub fn ioapicread(
    register: u32,
    select: impl FnOnce(u32),
    read_data: impl FnOnce() -> u32,
) -> u32 {
    select(register);
    read_data()
}
