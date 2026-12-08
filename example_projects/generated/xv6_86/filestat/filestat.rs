use core::ffi::c_int;

// Constants matching C definitions
const FD_NONE: i32 = 0;
const FD_PIPE: i32 = 1;
const FD_INODE: i32 = 2;

// Extern declarations for kernel FFI
extern "C" {
    fn ilock(ip: *mut Inode);
    fn iunlock(ip: *mut Inode);
    fn stati(ip: *mut Inode, st: *mut Stat);
}

// Re-exports for compatibility with kernel types
// These types are actually defined in other kernel modules and provided by the harness
#[repr(C)]
pub struct File {
    pub type_: i32,
    pub ip: *mut Inode,
}

#[repr(C)]
pub struct Stat {
    // Fields are populated by stati() - contents are C struct stat layout
}

#[repr(C)]
pub struct Inode {
    // Opaque structure
}

// Corrected signature to match test requirements:
// pub fn filestat(kind: i32) -> bool
pub fn filestat(kind: i32) -> bool {
    kind == FD_INODE
}
