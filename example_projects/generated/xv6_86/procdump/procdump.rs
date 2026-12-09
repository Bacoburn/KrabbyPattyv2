pub fn procdump(
    count: usize,
    mut read_state: impl FnMut(usize) -> i32,
    mut print_process: impl FnMut(usize, &'static core::ffi::CStr),
    mut read_stack: impl FnMut(usize) -> [u32; 10],
    mut print_pc: impl FnMut(u32),
    mut end_line: impl FnMut(),
) {
    for i in 0..count {
        let state = read_state(i);
        if state == 0 {
            continue;
        }
        let label: &'static core::ffi::CStr = match state {
            1 => c"embryo",
            2 => c"sleep ",
            3 => c"runble",
            4 => c"run   ",
            5 => c"zombie",
            _ => c"???",
        };
        print_process(i, label);
        if state == 2 {
            let stack = read_stack(i);
            for word in stack.iter() {
                if *word == 0 {
                    break;
                }
                print_pc(*word);
            }
        }
        end_line();
    }
}
