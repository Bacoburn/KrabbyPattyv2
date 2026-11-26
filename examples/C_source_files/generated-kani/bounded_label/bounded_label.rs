use std::io::BufRead;

pub fn valid_label(bytes: &[u8]) -> bool {
    if bytes.is_empty() || bytes.len() > 8 {
        return false;
    }
    for &b in bytes {
        if !((b >= b'A' && b <= b'Z') || (b >= b'a' && b <= b'z') || (b >= b'0' && b <= b'9') || b == b'-') {
            return false;
        }
    }
    true
}

fn main() {
    let stdin = std::io::stdin();
    let mut line = String::new();
    match stdin.lock().read_line(&mut line) {
        Ok(0) => {
            println!("invalid");
            return;
        }
        Ok(_) => {}
        Err(_) => {
            println!("invalid");
            return;
        }
    }

    // Strip trailing LF if present
    if line.ends_with('\n') {
        line.pop();
    }
    // Strip trailing CR if present (for CRLF line endings)
    if line.ends_with('\r') {
        line.pop();
    }

    let bytes = line.as_bytes();
    if valid_label(bytes) {
        println!("{}", line);
    } else {
        println!("invalid");
    }
}
