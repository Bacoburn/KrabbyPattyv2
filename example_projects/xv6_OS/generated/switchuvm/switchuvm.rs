pub fn switchuvm(
    has_process: bool,
    kernel_stack: u32,
    page_directory: u32,
    stack_size: u32,
    kernel_base: u32,
) -> Result<(u32, u32), i32> {
    if !has_process {
        return Err(1);
    }
    if kernel_stack == 0 {
        return Err(2);
    }
    if page_directory == 0 {
        return Err(3);
    }
    
    let stack_top = kernel_stack.wrapping_add(stack_size);
    let phys_pd = page_directory.wrapping_sub(kernel_base);
    
    Ok((stack_top, phys_pd))
}
