use core::ops::Mul;

pub fn begin_op(
    committing: bool,
    logged: i32,
    outstanding: i32,
    max_op_blocks: i32,
    log_capacity: i32,
) -> Option<i32> {
    if committing {
        return None;
    }

    // Compute: logged + (outstanding + 1) * max_op_blocks
    // Use checked arithmetic to ensure safety and detect overflow in debug builds
    let new_outstanding = outstanding.checked_add(1)?;
    let blocks_needed = new_outstanding.checked_mul(max_op_blocks)?;
    let total_needed = logged.checked_add(blocks_needed)?;

    // Check if total needed exceeds capacity (strict inequality)
    if total_needed > log_capacity {
        None
    } else {
        Some(new_outstanding)
    }
}
