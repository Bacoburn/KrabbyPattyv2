pub fn getcallerpcs(
    mut frame: u32,
    kernel_base: u32,
    mut read: impl FnMut(u32) -> (u32, u32),
) -> [u32; 10] {
    let mut result: [u32; 10] = [0u32; 10];

    for i in 0..10 {
        if frame == 0 {
            break;
        }
        if frame < kernel_base {
            break;
        }
        if frame == u32::MAX {
            break;
        }

        let (prev_frame, saved_pc) = read(frame);
        result[i] = saved_pc;
        frame = prev_frame;
    }

    result
}
