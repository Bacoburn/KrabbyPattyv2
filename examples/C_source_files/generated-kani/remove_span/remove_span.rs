use std::io::Read;
use std::io::{self, BufRead, Write};

pub fn span_end(len: usize, start: usize, count: usize) -> Option<usize> {
    // Check start doesn't exceed len
    if start > len {
        return None;
    }
    // Check that start + count doesn't overflow or exceed len - start
    // We need: start + count <= len, and no overflow in start + count
    match start.checked_add(count) {
        Some(end) if end <= len => Some(end),
        _ => None,
    }
}

fn main() {
    let stdin = io::stdin();
    let mut lock = stdin.lock();

    // Read a line (corresponds to fgets)
    let mut line = String::new();
    let bytes_read = lock.read_line(&mut line);
    if bytes_read.is_err() || bytes_read.unwrap() == 0 {
        // fgets returned NULL: no data read
        let mut stdout = io::stdout();
        let _ = writeln!(stdout, "invalid");
        return;
    }

    // The line should end with a newline (fgets includes the newline).
    // Strip trailing newline and any trailing whitespace from the text portion.
    // Actually, fgets reads up to (and including) newline or EOF or size limit.
    // We need to separate the text from the rest of the input.
    
    // C's fgets reads at most 64 bytes (sizeof text = 65, but reads at most 64 chars + NUL).
    // It stops at newline. So the first line is the text (up to 63 bytes of content + newline).
    // Then scanf reads the two integers from subsequent input.
    
    // Let's strip the newline from the line
    let text_line = line.trim_end_matches('\n').trim_end_matches('\r');
    
    // Actually, we need to be careful: fgets reads the text line (up to 63 chars + newline).
    // The text is the content before the newline, max 63 bytes.
    
    // Now read the rest of stdin to get the two integers
    let mut rest = String::new();
    let _ = lock.read_to_string(&mut rest);
    
    // Parse the two integers from rest
    let parts: Vec<&str> = rest.split_whitespace().collect();
    if parts.len() < 2 {
        let mut stdout = io::stdout();
        let _ = writeln!(stdout, "invalid");
        return;
    }
    
    let start_str = parts[0];
    let count_str = parts[1];
    
    // C uses %4d which means at most 4 digits, but we'll just parse as i32/i64 and check range
    let start: i64 = match start_str.parse() {
        Ok(v) => v,
        Err(_) => {
            let mut stdout = io::stdout();
            let _ = writeln!(stdout, "invalid");
            return;
        }
    };
    let count: i64 = match count_str.parse() {
        Ok(v) => v,
        Err(_) => {
            let mut stdout = io::stdout();
            let _ = writeln!(stdout, "invalid");
            return;
        }
    };
    
    // C checks start < 0 || count < 0
    if start < 0 || count < 0 {
        let mut stdout = io::stdout();
        let _ = writeln!(stdout, "invalid");
        return;
    }
    
    let start_usize = start as usize;
    let count_usize = count as usize;
    
    // The text is the line we read (without newline)
    let text = text_line.to_string();
    let len = text.len(); // byte length
    
    // Validate the span
    let end = match span_end(len, start_usize, count_usize) {
        Some(e) => e,
        None => {
            let mut stdout = io::stdout();
            let _ = writeln!(stdout, "invalid");
            return;
        }
    };
    
    // Remove the span [start_usize, end)
    let mut result = String::new();
    result.push_str(&text[..start_usize]);
    result.push_str(&text[end..]);
    
    let mut stdout = io::stdout();
    let _ = writeln!(stdout, "{}", result);
}
