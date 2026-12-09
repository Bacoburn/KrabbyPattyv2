pub fn end_op(outstanding: i32, committing: bool) -> Option<(i32, bool)> {
    // Return None if committing is true, equivalent to C panic
    if committing {
        return None;
    }
    
    // Decrement outstanding by one
    let new_outstanding = outstanding - 1;
    
    // Calculate do_commit flag (true exactly when new_outstanding is zero)
    let do_commit = new_outstanding == 0;
    
    Some((new_outstanding, do_commit))
}
