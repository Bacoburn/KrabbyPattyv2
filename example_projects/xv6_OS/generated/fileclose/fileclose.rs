use super::CloseAction;

pub fn fileclose(refs: i32, kind: i32) -> Option<(i32, CloseAction)> {
    if refs < 1 {
        return None;
    }

    let new_refs = refs - 1;

    if new_refs > 0 {
        Some((new_refs, CloseAction::Retain))
    } else {
        let action = match kind {
            1 => CloseAction::ClosePipe,
            2 => CloseAction::PutInode,
            _ => CloseAction::Release,
        };
        Some((0, action))
    }
}
