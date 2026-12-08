pub fn copyout(va: u32, remaining: u32) -> (u32, u32, u32) {
    const PGSIZE: u32 = 4096;
    
    let page_base = va & !(PGSIZE - 1);
    let offset = va & (PGSIZE - 1);
    let room = PGSIZE - offset;
    let len = if remaining < room { remaining } else { room };
    
    (page_base, offset, len)
}
