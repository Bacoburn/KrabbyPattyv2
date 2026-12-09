use core::convert::TryInto;

pub fn filewrite(
    writable: bool,
    kind: i32,
    count: i32,
    max_chunk: i32,
    mut write_pipe: impl FnOnce() -> i32,
    mut write_chunk: impl FnMut(i32, i32) -> i32,
) -> Result<i32, WriteError> {
    // Step 0: Non-writable file
    if !writable {
        return Ok(-1);
    }

    // Step 1: Pipe case (FD_PIPE = 1)
    if kind == 1 {
        let res = write_pipe();
        return Ok(res);
    }

    // Step 2: Inode case (FD_INODE = 2)
    if kind == 2 {
        // Zero/negative counts: no inode callback, handle per spec
        if count <= 0 {
            return if count == 0 { Ok(0) } else { Ok(-1) };
        }

        // Guard: max_chunk must be positive to avoid infinite loop
        if max_chunk <= 0 {
            return Ok(-1);
        }

        let mut completed: i32 = 0;

        // Loop while there's more to write
        while completed < count {
            let remaining = count - completed;
            // Compute requested = min(remaining, max_chunk)
            let requested = remaining.min(max_chunk);

            // Compute offset (in buffer) as u32 for safe arithmetic
            let offset_u = completed.try_into().ok().unwrap_or(0);
            let requested_u = requested.try_into().ok().unwrap_or(0);

            // Cast back to i32 for callback (safe due to earlier checks)
            let offset_i32: i32 = offset_u.try_into().unwrap_or(0);
            let requested_i32: i32 = requested_u.try_into().unwrap_or(0);

            // Call the chunk writer
            let result = write_chunk(offset_i32, requested_i32);

            // Handle negative return: abort and return Ok(-1)
            if result < 0 {
                return Ok(-1);
            }

            // Handle partial/zero write: ShortWrite
            if result == 0 || result != requested {
                return Err(WriteError::ShortWrite);
            }

            // Advance progress
            completed += result;
        }

        // Final check: all bytes written?
        return if completed == count { Ok(count) } else { Ok(-1) };
    }

    // Step 3: Invalid file type
    Err(WriteError::InvalidFile)
}
