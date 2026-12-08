pub fn exec(kind: u32, address: u32, memory: u32, file: u32) -> Result<Option<u32>, ()> {
    const ELF_PROG_LOAD: u32 = 1;
    
    if kind != ELF_PROG_LOAD {
        return Ok(None);
    }
    
    if memory < file {
        return Err(());
    }
    
    let end = address.wrapping_add(memory);
    if end < address {
        return Err(());
    }
    
    Ok(Some(end))
}
