pub fn consoleintr(
    character: i32,
    read: u32,
    committed: u32,
    edit: u32,
    mut peek: impl FnMut(u32) -> u8,
) -> InputAction {
    match character {
        16 => InputAction::Dump,
        21 => {
            let mut target = edit;
            while target != committed {
                let previous = target.wrapping_sub(1);
                if peek(previous) == 10 {
                    break;
                }
                target = previous;
            }
            if target == edit {
                InputAction::Ignore
            } else {
                InputAction::Erase(target)
            }
        }
        8 | 127 => {
            if edit == committed {
                InputAction::Ignore
            } else {
                InputAction::Erase(edit.wrapping_sub(1))
            }
        }
        0 => InputAction::Ignore,
        _ if edit.wrapping_sub(read) >= 128 => InputAction::Ignore,
        _ => {
            let byte = if character == 13 { 10 } else { character as u8 };
            InputAction::Append(
                byte,
                byte == 10 || byte == 4 || edit.wrapping_add(1) == read.wrapping_add(128),
            )
        }
    }
}
