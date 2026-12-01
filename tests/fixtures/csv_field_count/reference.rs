use std::io::Read;

pub fn csv_step(state: u8, byte: u8) -> Option<(u8, bool)> {
    const FIELD_START: u8 = 0;
    const UNQUOTED: u8 = 1;
    const QUOTED: u8 = 2;
    const AFTER_QUOTE: u8 = 3;

    if state == QUOTED {
        return Some(if byte == b'"' { (AFTER_QUOTE, false) } else { (QUOTED, false) });
    }
    if byte == b',' {
        return Some((FIELD_START, true));
    }
    if byte == b'"' && (state == FIELD_START || state == AFTER_QUOTE) {
        return Some((QUOTED, false));
    }
    if byte == b'"' || state == AFTER_QUOTE {
        return None;
    }
    if state == FIELD_START || state == UNQUOTED {
        return Some((UNQUOTED, false));
    }
    None
}

fn main() {
    let mut input = Vec::new();
    if std::io::stdin().read_to_end(&mut input).is_err() {
        eprintln!("read failed");
        std::process::exit(1);
    }

    let mut state: u8 = 0;
    let mut fields: usize = 1;
    let mut bytes: usize = 0;
    let mut reached_eof = true;

    for &byte in &input {
        if byte == b'\n' {
            reached_eof = false;
            break;
        }
        bytes += 1;
        if bytes > 1024 {
            println!("invalid");
            return;
        }
        match csv_step(state, byte) {
            Some((next, separates)) => {
                state = next;
                if separates {
                    fields += 1;
                }
            }
            None => {
                println!("invalid");
                return;
            }
        }
    }

    if state == 2 || (reached_eof && bytes == 0) {
        println!("invalid");
        return;
    }
    println!("{fields}");
}
