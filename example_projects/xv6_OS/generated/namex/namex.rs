pub fn namex(
    path: &[u8],
    want_parent: bool,
    mut next_component: impl FnMut(&[u8]) -> Option<(usize, [u8; 14])>,
    mut visit: impl FnMut([u8; 14], bool) -> bool,
) -> bool {
    // Start with the entire path slice (which is NUL-terminated)
    let mut remaining = path;

    loop {
        // Extract the next component from the remaining path
        match next_component(remaining) {
            None => {
                // No more components
                if want_parent {
                    // Stop-at-parent mode but no parent exists
                    return false;
                } else {
                    // Normal mode: successfully reached the end
                    return true;
                }
            }
            Some((offset, name)) => {
                // Compute the next remaining slice
                remaining = &remaining[offset..];

                // Determine if we should stop at parent:
                // stop_at_parent is true iff want_parent AND remaining slice starts with NUL (or is empty)
                let stop_at_parent = want_parent && (remaining.is_empty() || remaining[0] == b'\0');

                // Call visit for this component
                if !visit(name, stop_at_parent) {
                    return false;
                }

                // If stop_at_parent is true, we're done
                if stop_at_parent {
                    return true;
                }
            }
        }
    }
}
