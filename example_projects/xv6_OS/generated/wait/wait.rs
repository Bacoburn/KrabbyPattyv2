pub fn wait(
    slots: usize,
    killed: bool,
    mut child: impl FnMut(usize) -> Option<bool>,
) -> i32 {
    let mut any_live = false;
    
    for idx in 0..slots {
        match child(idx) {
            Some(true) => return idx as i32,
            Some(false) => any_live = true,
            None => {}
        }
    }
    
    if any_live && !killed {
        -1
    } else {
        -2
    }
}
