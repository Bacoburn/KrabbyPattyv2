pub fn switchkvm(virtual_address: u32, kernel_base: u32) -> u32 {
    virtual_address.wrapping_sub(kernel_base)
}
