/// Translation of xv6 `iunlockput`: release the inode sleeplock, then drop the
/// inode reference.
///
/// The C reference is:
///
/// ```c
/// void iunlockput(struct inode *ip) {
///   iunlock(ip);
///   iput(ip);
/// }
/// ```
///
/// The adapter supplies the real `iunlock`/`iput` behavior as the `unlock` and
/// `put` closures. This function contributes exactly two things to that contract:
///
/// * the fixed order of the two side effects (`unlock` strictly before `put`),
///   so the sleeplock is released while the inode is still valid; and
/// * the guarantee that both closures observe the same, unmodified inode token.
///
/// The token is taken by value and only bounded by `Copy`; it is passed straight
/// through to each closure with no rebase, offset, borrow, or validation. The
/// return type is unit, matching the `void` C function. No locking, branching,
/// or extra effects are introduced here.
pub fn iunlockput<T: Copy>(
    inode: T,
    unlock: impl FnOnce(T),
    put: impl FnOnce(T),
) {
    // Take ownership of the token once; `T: Copy` lets both calls receive the
    // identical original value by copy.
    let ip = inode;

    // Step 1: mirrors `iunlock(ip)`. Releases the sleeplock on the inode while
    // the inode is still valid. Must run first.
    unlock(ip);

    // Step 2: mirrors `iput(ip)`. Drops the inode reference, which may free or
    // recycle the inode. Must run second, after the lock has been released.
    put(ip);
}
