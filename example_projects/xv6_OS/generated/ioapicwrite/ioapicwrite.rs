pub fn ioapicwrite(
    register: u32,
    value: u32,
    select: impl FnOnce(u32),
    write_data: impl FnOnce(u32),
) {
    select(register);
    write_data(value);
}
