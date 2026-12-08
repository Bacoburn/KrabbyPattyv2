pub fn fileread(
    readable: bool,
    kind: i32,
    read_pipe: impl FnOnce() -> i32,
    read_inode: impl FnOnce() -> i32,
) -> Result<i32, ()> {
    if !readable {
        return Ok(-1);
    }

    match kind {
        1 => Ok(read_pipe()),
        2 => Ok(read_inode()),
        _ => Err(()),
    }
}

pub fn advance_file_offset(offset: u32, result: i32) -> u32 {
    if result > 0 {
        offset.wrapping_add(result as u32)
    } else {
        offset
    }
}
