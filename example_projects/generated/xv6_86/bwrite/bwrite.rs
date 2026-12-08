pub fn bwrite(
    locked: bool,
    flags: i32,
    submit: impl FnOnce(i32),
) -> Result<(), ()> {
    if !locked {
        return Err(());
    }
    
    let dirty_flags = flags | 0x4;
    submit(dirty_flags);
    Ok(())
}
