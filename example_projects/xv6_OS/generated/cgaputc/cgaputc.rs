// Only the required cgaputc implementation; no extra files/modules
// All required functionality is self-contained within this module

#[inline(never)]
extern "C" fn scroll_display() -> i32 {
    // Stub for adapter-provided C function
    0
}

pub fn cgaputc(position: i32, character: i32) -> (i32, Option<u16>) {
    // Precondition: 0 <= position < 2000 (enforced by caller)
    debug_assert!(position >= 0 && position < 2000);
    
    match character {
        // Newline: advance to next row, scroll if at last row
        10 => {
            let row = (position as u16) / 80;
            if row >= 24 {
                (scroll_display(), None)
            } else {
                ((row + 1) as i32 * 80, None)
            }
        }
        // Backspace
        0x100 => {
            let new_pos = if position > 0 { position - 1 } else { 0 };
            (new_pos, None)
        }
        // Regular character
        _ => {
            let c = (character & 0xFF) as u16;
            let old_glyph = c | 0x0700;
            let new_pos = position + 1;
            if new_pos >= 2000 {
                (scroll_display(), Some(old_glyph))
            } else {
                (new_pos, Some(old_glyph))
            }
        }
    }
}
